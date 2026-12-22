//! Kaiku's own songs, written as FastTracker 2 modules from the game's
//! music: the echo theme and the band's chords. Once written they are songs
//! like the others (and open in any tracker: MilkyTracker, OpenMPT).
//!
//! ```text
//! cargo test --release compose_songs -- --ignored
//! ```

use crate::music::{BRIGHT, DARK, THEME};

/// One cell of a pattern: tracker note (1 = C-0, 97 = key off, 0 none),
/// instrument (from 1), volume column (0x10 + 0..=64, 0 none).
#[derive(Clone, Copy, Default)]
struct Cell {
    note: u8,
    ins: u8,
    vol: u8,
}

/// A MIDI note as an XM note (MIDI 60 = C-4 = 49).
fn xm(midi: i32) -> u8 {
    (midi - 11).clamp(1, 96) as u8
}

fn on(midi: i32, ins: u8, vol: u8) -> Cell {
    Cell { note: xm(midi), ins, vol: 0x10 + vol.min(64) }
}

const OFF: Cell = Cell { note: 97, ins: 0, vol: 0 };

struct Pattern {
    rows: Vec<Vec<Cell>>,
}

impl Pattern {
    fn new(channels: usize) -> Pattern {
        Pattern { rows: vec![vec![Cell::default(); channels]; 64] }
    }
    fn set(&mut self, row: usize, ch: usize, c: Cell) {
        if row < self.rows.len() {
            self.rows[row][ch] = c;
        }
    }
}

/// A sample: 16-bit frames, looped from `lp` to the end or played once,
/// with an optional volume envelope (points in ticks, the sustain point).
struct Instr {
    name: &'static str,
    frames: Vec<i16>,
    lp: Option<usize>,
    env: Option<(&'static [(u16, u16)], u8)>,
    fadeout: u16,
}

/// One cycle of a waveform, 32 frames: at C-4 (8363 frames a second) it
/// sounds a C, so the notes sound as they are named.
fn cycle(f: impl Fn(f32) -> f32) -> Vec<i16> {
    (0..32).map(|i| (f(i as f32 / 32.0) * 20000.0) as i16).collect()
}

fn square(duty: f32) -> Vec<i16> {
    cycle(|p| if p < duty { 1.0 } else { -1.0 })
}

fn triangle() -> Vec<i16> {
    cycle(|p| 1.0 - 4.0 * (p - 0.5).abs())
}

fn noise(seconds: f32, decay: f32, bright: f32, seed: u32) -> Vec<i16> {
    let n = (8363.0 * seconds) as usize;
    let (mut s, mut lp) = (seed, 0.0f32);
    (0..n)
        .map(|i| {
            s ^= s << 13;
            s ^= s >> 17;
            s ^= s << 5;
            let w = s as f32 / u32::MAX as f32 * 2.0 - 1.0;
            lp += (w - lp) * (1.0 - bright);
            let x = w * bright + lp * (1.0 - bright);
            (x * (-(i as f32) / 8363.0 / decay).exp() * 24000.0) as i16
        })
        .collect()
}

fn kick() -> Vec<i16> {
    let n = (8363.0 * 0.3) as usize;
    let mut ph = 0.0f32;
    (0..n)
        .map(|i| {
            let t = i as f32 / 8363.0;
            let f = 45.0 + 120.0 * (-t / 0.04).exp();
            ph += f / 8363.0;
            ((ph * std::f32::consts::TAU).sin() * (-t / 0.12).exp() * 30000.0) as i16
        })
        .collect()
}

fn snare() -> Vec<i16> {
    let tone: Vec<i16> = (0..(8363.0 * 0.18) as usize)
        .map(|i| {
            let t = i as f32 / 8363.0;
            ((t * 185.0 * std::f32::consts::TAU).sin() * (-t / 0.05).exp() * 9000.0) as i16
        })
        .collect();
    let mut n = noise(0.18, 0.06, 0.7, 0x5eed_1234);
    for (a, b) in n.iter_mut().zip(tone) {
        *a = a.saturating_add(b);
    }
    n
}

/// Writes a module as FastTracker 2 XM (version 1.04, linear frequencies).
fn write_xm(name: &str, speed: u16, bpm: u16, order: &[u8], restart: u16, patterns: &[Pattern], instrs: &[Instr]) -> Vec<u8> {
    let ch = patterns[0].rows[0].len() as u16;
    let mut w = Vec::new();
    let text = |w: &mut Vec<u8>, s: &str, n: usize| {
        let mut b = s.as_bytes().to_vec();
        b.resize(n, 0);
        w.extend_from_slice(&b[..n]);
    };
    w.extend_from_slice(b"Extended Module: ");
    text(&mut w, name, 20);
    w.push(0x1a);
    text(&mut w, "Kaiku", 20);
    w.extend_from_slice(&0x0104u16.to_le_bytes());
    w.extend_from_slice(&276u32.to_le_bytes());
    for v in [order.len() as u16, restart, ch, patterns.len() as u16, instrs.len() as u16, 1, speed, bpm] {
        w.extend_from_slice(&v.to_le_bytes());
    }
    let mut ord = order.to_vec();
    ord.resize(256, 0);
    w.extend_from_slice(&ord);
    for p in patterns {
        let mut data = Vec::new();
        for row in &p.rows {
            for c in row {
                let mask = 0x80 | (c.note != 0) as u8 | ((c.ins != 0) as u8) << 1 | ((c.vol != 0) as u8) << 2;
                data.push(mask);
                for (bit, v) in [(1, c.note), (2, c.ins), (4, c.vol)] {
                    if mask & bit != 0 {
                        data.push(v);
                    }
                }
            }
        }
        w.extend_from_slice(&9u32.to_le_bytes());
        w.push(0);
        w.extend_from_slice(&(p.rows.len() as u16).to_le_bytes());
        w.extend_from_slice(&(data.len() as u16).to_le_bytes());
        w.extend_from_slice(&data);
    }
    for ins in instrs {
        w.extend_from_slice(&263u32.to_le_bytes());
        text(&mut w, ins.name, 22);
        w.push(0);
        w.extend_from_slice(&1u16.to_le_bytes());
        w.extend_from_slice(&40u32.to_le_bytes());
        w.extend_from_slice(&[0u8; 96]);
        let mut env = [0u8; 48];
        let (points, sustain) = ins.env.unwrap_or((&[], 0));
        for (i, (x, y)) in points.iter().enumerate() {
            env[i * 4..i * 4 + 2].copy_from_slice(&x.to_le_bytes());
            env[i * 4 + 2..i * 4 + 4].copy_from_slice(&y.to_le_bytes());
        }
        w.extend_from_slice(&env);
        w.extend_from_slice(&[0u8; 48]);
        let env_on = if points.is_empty() { 0 } else { 1 | 2 };
        w.extend_from_slice(&[points.len() as u8, 0, sustain, 0, 0, 0, 0, 0, env_on, 0, 0, 0, 0, 0]);
        w.extend_from_slice(&ins.fadeout.to_le_bytes());
        w.extend_from_slice(&[0u8; 22]);
        // the sample header
        let bytes = ins.frames.len() as u32 * 2;
        let (ls, ll, ty) = match ins.lp {
            Some(s) => (s as u32 * 2, bytes - s as u32 * 2, 1 | 16),
            None => (0, 0, 16),
        };
        for v in [bytes, ls, ll] {
            w.extend_from_slice(&v.to_le_bytes());
        }
        w.extend_from_slice(&[64, 0, ty, 128, 0, 0]);
        text(&mut w, ins.name, 22);
        // 16-bit frames, delta-coded
        let mut last = 0i16;
        for &f in &ins.frames {
            w.extend_from_slice(&f.wrapping_sub(last).to_le_bytes());
            last = f;
        }
    }
    w
}

/// Echoes: the theme as chiptune, bright, 104 bpm.
fn echoes() -> Vec<u8> {
    const LEAD: u8 = 1;
    const ARP: u8 = 2;
    const BASS: u8 = 3;
    const KICK: u8 = 4;
    const SNARE: u8 = 5;
    const HAT: u8 = 6;
    let instrs = vec![
        Instr { name: "lead", frames: square(0.5), lp: Some(0), env: Some((&[(0, 64), (6, 44), (30, 40), (50, 0)], 2)), fadeout: 900 },
        Instr { name: "arp", frames: square(0.25), lp: Some(0), env: Some((&[(0, 64), (3, 20), (8, 0)], 0)), fadeout: 0 },
        Instr { name: "bass", frames: square(0.5), lp: Some(0), env: Some((&[(0, 64), (4, 36), (10, 0)], 0)), fadeout: 0 },
        Instr { name: "kick", frames: kick(), lp: None, env: None, fadeout: 0 },
        Instr { name: "snare", frames: snare(), lp: None, env: None, fadeout: 0 },
        Instr { name: "hat", frames: noise(0.05, 0.015, 0.95, 0x00ab_cdef), lp: None, env: None, fadeout: 0 },
    ];
    // channels: lead, arp, bass, kick, snare and hats
    let bar = |p: &mut Pattern, b: usize, chord: [i32; 3], arp: bool, bass: bool, drums: u8| {
        for s in 0..16 {
            let r = b * 16 + s;
            if arp {
                // below the lead, so the lead stays the top voice
                let n = chord[s % 3] + if s % 6 >= 3 { 12 } else { 0 };
                p.set(r, 1, on(n, ARP, 26));
            }
            if bass && s % 2 == 0 {
                p.set(r, 2, on(chord[0] - 12, BASS, 44));
            }
            if drums >= 1 && s % 4 == 0 {
                p.set(r, 3, on(60, KICK, 60));
            }
            if drums >= 2 {
                if s == 4 || s == 12 {
                    p.set(r, 4, on(60, SNARE, 50));
                } else if s % 2 == 1 {
                    p.set(r, 4, on(72, HAT, 18));
                }
            }
        }
    };
    let theme = |p: &mut Pattern, from: usize, shift: i32, stretch: usize, vol: u8| {
        for &(at, pitch, len) in THEME.iter() {
            let r = from + at as usize * stretch;
            p.set(r, 0, on(pitch + shift, LEAD, vol));
            let end = r + (len as usize * stretch).saturating_sub(1).max(1);
            if end < 64 && p.rows[end][0].note == 0 {
                p.set(end, 0, OFF);
            }
        }
    };
    let mut ps = vec![];
    // 0: the receiver warms up: arpeggio and bass, the kick creeps in
    let mut p = Pattern::new(5);
    for (b, &chord) in BRIGHT.iter().enumerate() {
        bar(&mut p, b, chord, true, b >= 1, if b >= 2 { 1 } else { 0 });
    }
    ps.push(p);
    // 1: the theme, twice
    let mut p = Pattern::new(5);
    for (b, &chord) in BRIGHT.iter().enumerate() {
        bar(&mut p, b, chord, true, true, 2);
    }
    theme(&mut p, 0, 0, 1, 48);
    theme(&mut p, 32, 0, 1, 48);
    ps.push(p);
    // 2: the far side: the dark chords, the theme at half speed, no snare
    let mut p = Pattern::new(5);
    for (b, &chord) in DARK.iter().enumerate() {
        bar(&mut p, b, chord, true, true, 1);
    }
    theme(&mut p, 0, -12, 2, 44);
    ps.push(p);
    // 3: the theme again, the second time an octave up
    let mut p = Pattern::new(5);
    for (b, &chord) in BRIGHT.iter().enumerate() {
        bar(&mut p, b, chord, true, true, 2);
    }
    theme(&mut p, 0, 0, 1, 48);
    theme(&mut p, 32, 12, 1, 40);
    ps.push(p);
    write_xm("Echoes", 6, 104, &[0, 1, 2, 3, 1], 1, &ps, &instrs)
}

/// Far Side: deep in enemy space, the theme slowed and broken, 84 bpm.
fn far_side() -> Vec<u8> {
    const LEAD: u8 = 1;
    const PAD: u8 = 2;
    const BASS: u8 = 3;
    const KICK: u8 = 4;
    const HAT: u8 = 5;
    let instrs = vec![
        Instr { name: "lead", frames: triangle(), lp: Some(0), env: Some((&[(0, 0), (4, 64), (40, 40), (90, 0)], 2)), fadeout: 500 },
        Instr { name: "pad", frames: triangle(), lp: Some(0), env: Some((&[(0, 0), (24, 48), (64, 0)], 1)), fadeout: 300 },
        Instr { name: "bass", frames: triangle(), lp: Some(0), env: Some((&[(0, 0), (3, 64), (60, 30), (100, 0)], 2)), fadeout: 400 },
        Instr { name: "kick", frames: kick(), lp: None, env: None, fadeout: 0 },
        Instr { name: "hat", frames: noise(0.07, 0.02, 0.95, 0x0123_4567), lp: None, env: None, fadeout: 0 },
    ];
    // channels: lead, pad (three), bass, kick, hats
    let bar = |p: &mut Pattern, b: usize, chord: [i32; 3], drums: bool| {
        let r = b * 16;
        for (i, &n) in chord.iter().enumerate() {
            p.set(r, 1 + i, on(n, PAD, 30));
            p.set(r + 15, 1 + i, OFF);
        }
        p.set(r, 4, on(chord[0] - 12, BASS, 52));
        p.set(r + 14, 4, OFF);
        if drums {
            p.set(r, 5, on(60, KICK, 56));
            p.set(r + 8, 5, on(60, KICK, 40));
            p.set(r + 6, 6, on(72, HAT, 14));
            p.set(r + 14, 6, on(72, HAT, 20));
        }
    };
    let theme = |p: &mut Pattern, from: usize, shift: i32, drop: &[usize], vol: u8| {
        for (i, &(at, pitch, len)) in THEME.iter().enumerate() {
            if drop.contains(&i) {
                continue;
            }
            let r = from + at as usize * 2;
            p.set(r, 0, on(pitch + shift, LEAD, vol));
            let end = r + len as usize * 2 - 1;
            if end < 64 {
                p.set(end, 0, OFF);
            }
        }
    };
    let mut ps = vec![];
    let mut p = Pattern::new(7);
    for (b, &chord) in DARK.iter().enumerate() {
        bar(&mut p, b, chord, false);
    }
    ps.push(p);
    let mut p = Pattern::new(7);
    for (b, &chord) in DARK.iter().enumerate() {
        bar(&mut p, b, chord, true);
    }
    theme(&mut p, 0, 0, &[], 44);
    ps.push(p);
    // a faint echo: notes drop out
    let mut p = Pattern::new(7);
    for (b, &chord) in DARK.iter().enumerate() {
        bar(&mut p, b, chord, true);
    }
    theme(&mut p, 0, 0, &[2, 5, 8], 36);
    ps.push(p);
    let mut p = Pattern::new(7);
    for (b, &chord) in BRIGHT.iter().enumerate() {
        bar(&mut p, b, chord, true);
    }
    theme(&mut p, 0, -12, &[], 48);
    ps.push(p);
    write_xm("Far Side", 6, 84, &[0, 1, 2, 3, 1], 1, &ps, &instrs)
}

#[test]
#[ignore]
fn compose_songs() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/data/music/");
    std::fs::write(format!("{dir}kaiku-echoes.xm"), echoes()).unwrap();
    std::fs::write(format!("{dir}kaiku-far-side.xm"), far_side()).unwrap();
}

#[cfg(feature = "sound")]
#[test]
fn our_songs_load_and_play() {
    for bytes in [echoes(), far_side()] {
        let m = xmrs::prelude::Module::load(&bytes).expect("loads");
        let mut p = xmrsplayer::prelude::XmrsPlayer::new(&m, 22_050, 0);
        p.set_max_loop_count(1);
        let mut n = 0usize;
        let mut loud = 0usize;
        for x in p {
            n += 1;
            loud += (x.unsigned_abs() > 500) as usize;
        }
        // five patterns of 64 rows
        let secs = n as f32 / 44_100.0;
        assert!((40.0..70.0).contains(&secs), "{secs} s");
        assert!(loud > n / 4, "sounds most of the time: {loud} of {n}");
    }
}
