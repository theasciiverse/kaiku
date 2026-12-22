//! A tracker song playing under a sector, and the instruments the game
//! borrows from it.
//!
//! The deck plays the module and says when each row starts, so the band can
//! keep time with it: the echo theme, and the effects, which wait for the
//! next row and sound on the song's own instruments, in its key.

use super::{SR, SRF};
use crate::songs::{Measured, SONGS};
use std::sync::{Arc, OnceLock};
use xmrs::prelude::*;
use xmrsplayer::prelude::XmrsPlayer;

static MODULES: OnceLock<Vec<OnceLock<Option<&'static Module>>>> = OnceLock::new();

/// A song's module, loaded once and kept for the run of the program.
pub fn module(i: usize) -> Option<&'static Module> {
    let cells = MODULES.get_or_init(|| (0..SONGS.len()).map(|_| OnceLock::new()).collect());
    *cells.get(i)?.get_or_init(|| match Module::load(SONGS[i].bytes) {
        Ok(m) => Some(Box::leak(Box::new(m))),
        Err(e) => {
            log::warn!("song {} does not load: {e:?}", SONGS[i].file);
            None
        }
    })
}

/// Loads every song away from the audio thread, so none waits on it.
pub fn preload() {
    std::thread::spawn(|| {
        for i in 0..SONGS.len() {
            module(i);
        }
    });
}

/// One of the song's samples, ready to play at any note.
pub struct Smp {
    pub data: Vec<f32>,
    /// loop start and length, in frames
    pub lp: Option<(usize, usize)>,
    /// the rate (frames a second) at which it plays C-4
    pub c4: f32,
    pub vol: f32,
}

impl Smp {
    /// Frames to step each output sample to play tracker note `note` (C-4 = 48).
    pub fn step(&self, note: f32) -> f64 {
        (self.c4 * 2f32.powf((note - 48.0) / 12.0) / SRF) as f64
    }
}

fn smp(m: &Module, ins: u16, note: u8) -> Option<Arc<Smp>> {
    let InstrumentType::Default(d) = &m.instrument.get(ins as usize)?.instr_type else { return None };
    let at = d.keyboard.sample_for_pitch.get(note as usize).copied().flatten();
    let s = at.and_then(|i| d.sample.get(i)).and_then(|s| s.as_ref()).or_else(|| d.sample.iter().flatten().next())?;
    let data: Vec<f32> = match s.data.as_ref()? {
        SampleDataType::Mono8(x) => x.iter().map(|&v| v as f32 / 128.0).collect(),
        SampleDataType::Mono16(x) => x.iter().map(|&v| v as f32 / 32768.0).collect(),
        SampleDataType::Stereo8(x) => x.chunks(2).map(|c| c[0] as f32 / 128.0).collect(),
        SampleDataType::Stereo16(x) => x.chunks(2).map(|c| c[0] as f32 / 32768.0).collect(),
        SampleDataType::StereoFloat(x) => x.chunks(2).map(|c| c[0]).collect(),
    };
    if data.is_empty() {
        return None;
    }
    let lp = (s.loop_flag != LoopType::No && s.loop_length > 1).then(|| {
        let start = (s.loop_start as usize).min(data.len() - 1);
        (start, (s.loop_length as usize).min(data.len() - start).max(1))
    });
    let finetune = PitchDelta::from_q8_8(xmrs::core::fixed::fixed::Q8_8::from_raw((s.finetune.to_f32() * 256.0) as i16));
    let c4 = PeriodHelper::new(m.frequency_type, false)
        .relative_pitch_to_c4freq(s.relative_pitch, finetune)
        .map(|f| f.raw_q24_8() as f32 / 256.0)
        .unwrap_or(8363.0);
    Some(Arc::new(Smp { data, lp, c4, vol: s.volume.to_f32().clamp(0.1, 1.0) }))
}

pub struct Deck {
    pub song: usize,
    pub m: &'static Measured,
    player: XmrsPlayer<'static>,
    /// the song's lead, kick and snare, for the theme and the effects
    pub lead: Option<Arc<Smp>>,
    pub kick: Option<(Arc<Smp>, u8)>,
    pub snare: Option<(Arc<Smp>, u8)>,
    /// the row sounding (pattern, row), and samples into it
    at: (usize, usize),
    pub since_row: u32,
    /// how long the last row lasted, in samples
    pub row_len: u32,
    /// fades in as it starts and out as it leaves
    pub level: f32,
    pub leaving: bool,
}

impl Deck {
    pub fn new(song: usize) -> Option<Deck> {
        let module = module(song)?;
        let m = SONGS[song].measured()?;
        let player = XmrsPlayer::new(module, SR, 0);
        let lead = (m.lead_ins != u16::MAX).then(|| smp(module, m.lead_ins, m.lead_note)).flatten();
        let kick = m.kick.and_then(|(i, n)| Some((smp(module, i, n)?, n)));
        let snare = m.snare.and_then(|(i, n)| Some((smp(module, i, n)?, n)));
        log::info!("song: {} ({} by {})", SONGS[song].file, SONGS[song].title, SONGS[song].composer);
        Some(Deck { song, m, player, lead, kick, snare, at: (usize::MAX, 0), since_row: 0, row_len: SR / 8, level: 0.0, leaving: false })
    }

    /// The next sample, mono and brought to the common loudness, and the row
    /// if one starts with it.
    pub fn next(&mut self) -> (f32, Option<usize>) {
        let (l, r) = (self.player.next().unwrap_or(0), self.player.next().unwrap_or(0));
        let at = (self.player.playing_pattern(), self.player.playing_row());
        self.since_row += 1;
        let row = if at != self.at {
            self.at = at;
            if self.since_row > 32 {
                self.row_len = self.since_row;
            }
            self.since_row = 0;
            Some(at.1)
        } else {
            None
        };
        ((l as f32 + r as f32) / 65536.0 * self.m.gain, row)
    }

    /// Samples until the next row should start.
    pub fn to_next_row(&self) -> u32 {
        self.row_len.saturating_sub(self.since_row)
    }

    /// What to add to the theme's pitches (written in A minor, as MIDI notes)
    /// for tracker notes on the lead, in its key and near where it plays.
    pub fn theme_shift(&self) -> f32 {
        // the theme's middle, A4 (MIDI 69 = tracker 57), moved to the lead's key
        let mid = 57 + self.m.lead_key as i32;
        let want = (self.m.lead_note as i32).clamp(48, 72);
        let oct = ((want - mid) as f32 / 12.0).round() as i32;
        (self.m.lead_key as i32 + 12 * oct - 12) as f32
    }
}

/// A note on one of the song's samples.
pub struct Hit {
    smp: Arc<Smp>,
    pos: f64,
    step: f64,
    vol: f32,
    /// samples it holds, then samples it takes to die away
    hold: f32,
    release: f32,
    age: f32,
    pub send: f32,
}

impl Hit {
    pub fn new(smp: Arc<Smp>, note: f32, vol: f32, hold: f32, release: f32, send: f32) -> Hit {
        let step = smp.step(note);
        let vol = vol * smp.vol;
        Hit { smp, pos: 0.0, step, vol, hold: hold * SRF, release: release * SRF, age: 0.0, send }
    }

    pub fn done(&self) -> bool {
        self.age > self.hold + self.release || (self.smp.lp.is_none() && self.pos as usize + 1 >= self.smp.data.len())
    }

    pub fn sample(&mut self) -> f32 {
        let d = &self.smp.data;
        let i = self.pos as usize;
        if i + 1 >= d.len() && self.smp.lp.is_none() {
            return 0.0;
        }
        let frac = (self.pos - i as f64) as f32;
        let a = d[i.min(d.len() - 1)];
        let b = d[(i + 1).min(d.len() - 1)];
        let env = if self.age < 64.0 {
            self.age / 64.0
        } else if self.age < self.hold {
            1.0
        } else {
            (-(self.age - self.hold) / self.release.max(1.0) * 5.0).exp()
        };
        self.age += 1.0;
        self.pos += self.step;
        if let Some((start, len)) = self.smp.lp {
            let end = (start + len) as f64;
            while self.pos >= end {
                self.pos -= len as f64;
            }
        }
        (a + (b - a) * frac) * self.vol * env
    }
}

/// What the game and the band share about the songs: the effects waiting to
/// be played on the song's instruments, and which instruments there are.
#[derive(Default)]
pub struct Shared {
    pub cues: std::sync::Mutex<Vec<Cue>>,
    /// a song is playing that has drums to hit
    pub drums: std::sync::atomic::AtomicBool,
    /// the song playing now, as its index in `SONGS` plus one (0: none)
    pub now: std::sync::atomic::AtomicU32,
}

impl Shared {
    /// Whether this cue can be played on the song now; if so it is taken.
    pub fn offer(&self, cue: Cue) -> bool {
        use std::sync::atomic::Ordering::Relaxed;
        let ok = match cue {
            Cue::Kill | Cue::BigKill | Cue::PodBroken | Cue::Shrapnel => self.drums.load(Relaxed),
            _ => false,
        };
        if ok {
            if let Ok(mut q) = self.cues.lock() {
                q.push(cue);
            }
        }
        ok
    }
}

use crate::game::cue::Cue;

/// A note to play some rows from now.
struct Later {
    rows: u32,
    smp: Arc<Smp>,
    note: f32,
    vol: f32,
    hold: f32,
}

/// The songs as the band plays them.
pub struct Live {
    pub shared: Arc<Shared>,
    pub deck: Option<Deck>,
    /// the song before, fading out
    old: Option<Deck>,
    hits: Vec<Hit>,
    /// effects waiting for the next row
    queued: Vec<Cue>,
    later: Vec<Later>,
}

impl Live {
    pub fn new(shared: Arc<Shared>) -> Live {
        Live { shared, deck: None, old: None, hits: Vec::with_capacity(16), queued: vec![], later: vec![] }
    }

    /// A song is playing (and past its first moment).
    pub fn playing(&self) -> bool {
        self.deck.as_ref().is_some_and(|d| d.level > 0.3)
    }

    /// Plays `song` (or none), changing over smoothly.
    pub fn want(&mut self, song: Option<usize>) {
        use std::sync::atomic::Ordering::Relaxed;
        if self.deck.as_ref().map(|d| d.song) != song {
            if let Some(mut d) = self.deck.take() {
                d.leaving = true;
                self.old = Some(d);
            }
            self.deck = song.and_then(Deck::new);
            self.later.clear();
        }
        let d = self.deck.as_ref();
        self.shared.drums.store(d.is_some_and(|d| d.kick.is_some() || d.snare.is_some()), Relaxed);
        self.shared.now.store(d.map_or(0, |d| d.song as u32 + 1), Relaxed);
    }

    /// Takes the effects the game asked for: those due soon wait for the
    /// next row, the rest (the row is far off) sound now, in key.
    pub fn take_cues(&mut self) {
        let cues: Vec<Cue> = match self.shared.cues.lock() {
            Ok(mut q) => std::mem::take(&mut *q),
            Err(_) => return,
        };
        let soon = self.deck.as_ref().is_some_and(|d| d.to_next_row() < SR / 22);
        for c in cues {
            if soon {
                self.queued.push(c);
            } else {
                self.cue(c);
            }
        }
    }

    fn cue(&mut self, cue: Cue) {
        let Some(d) = &self.deck else { return };
        match cue {
            Cue::Kill | Cue::PodBroken | Cue::Shrapnel => {
                let drum = if cue == Cue::Kill { d.kick.clone().or(d.snare.clone()) } else { d.snare.clone().or(d.kick.clone()) };
                if let Some((s, n)) = drum {
                    self.hits.push(Hit::new(s, n as f32, 0.45, 1.0, 0.3, 0.1));
                }
            }
            Cue::BigKill => {
                if let Some((s, n)) = d.kick.clone() {
                    self.hits.push(Hit::new(s, n as f32, 0.6, 1.0, 0.3, 0.1));
                }
                if let Some((s, n)) = d.snare.clone() {
                    self.later.push(Later { rows: 1, smp: s, note: n as f32, vol: 0.5, hold: 1.0 });
                }
            }
            _ => {}
        }
    }

    /// A new row: the effects that waited for it, and the notes due.
    pub fn on_row(&mut self) {
        for c in std::mem::take(&mut self.queued) {
            self.cue(c);
        }
        let mut due = vec![];
        self.later.retain_mut(|l| {
            if l.rows == 0 {
                due.push(Hit::new(l.smp.clone(), l.note, l.vol, l.hold, 0.2, 0.4));
                false
            } else {
                l.rows -= 1;
                true
            }
        });
        self.hits.extend(due);
    }

    /// Plays a theme note on the song's lead, over Kaiku's own songs only:
    /// they are built on the theme's chords, so it fits them. The other
    /// songs' chords are not known, so the theme stays out of them.
    pub fn theme(&mut self, pitch: f32, vol: f32, hold: f32, release: f32, send: f32) -> bool {
        let Some(d) = self.deck.as_ref().filter(|d| crate::songs::SONGS[d.song].composer == "Kaiku") else { return false };
        let Some(lead) = d.lead.clone() else { return false };
        let note = pitch + d.theme_shift();
        self.hits.push(Hit::new(lead, note, vol, hold, release, send));
        true
    }

    /// One sample: the songs (dry) and the borrowed notes (dry and to the
    /// echo), and the row if a new one starts.
    pub fn sample(&mut self) -> (f32, f32, Option<usize>) {
        let (mut dry, mut send, mut row) = (0.0, 0.0, None);
        if let Some(d) = &mut self.deck {
            let (x, r) = d.next();
            d.level = (d.level + 1.0 / SRF).min(1.0);
            dry += x * d.level;
            row = r;
        }
        if let Some(d) = &mut self.old {
            let (x, _) = d.next();
            d.level -= 1.0 / SRF;
            dry += x * d.level.max(0.0);
            if d.level <= 0.0 {
                self.old = None;
            }
        }
        for h in &mut self.hits {
            let x = h.sample();
            dry += x;
            send += x * h.send;
        }
        self.hits.retain(|h| !h.done());
        if self.hits.len() > 24 {
            self.hits.remove(0);
        }
        (dry, send, row)
    }
}
