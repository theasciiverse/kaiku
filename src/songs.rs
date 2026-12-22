//! The songs: tracker modules (MOD, XM, IT) that play under the sectors.
//!
//! Each song is bundled whole, credited here and in `data/music/MUSIC.md`.
//! What the game needs to know about a song (its key, its drum and lead
//! channels, the instruments the effects borrow) is measured by the survey
//! below and kept in `songs_measured.rs`; run it again after adding a song:
//!
//! ```text
//! cargo test --release song_survey -- --ignored --nocapture
//! ```

// without the `sound` feature nothing plays the songs
#![cfg_attr(not(feature = "sound"), allow(dead_code))]

mod measured;
#[cfg(test)]
mod compose;

/// What the survey found in a song. The key's fit and the drum and lead
/// channels are measured but not used while the songs play as written.
#[derive(Debug, Clone, Copy)]
#[allow(dead_code)]
pub struct Measured {
    /// the key as it sounds: its minor's tonic in semitones from A (-6..=5)
    pub key: i8,
    /// how surely the key fits, -1..1 (under 0.6 is doubtful)
    pub fit: f32,
    /// rows to a sixteenth note
    pub rows: u8,
    /// channels that carry the drums, from 0
    pub drums: &'static [u8],
    /// channels that carry the lead
    pub lead: &'static [u8],
    /// the lead instrument (u16::MAX: none found), the note it plays around,
    /// and its key in its own note names (as `key`)
    pub lead_ins: u16,
    pub lead_note: u8,
    pub lead_key: i8,
    /// the kick and the snare: instrument and the note the song plays it at
    pub kick: Option<(u16, u8)>,
    pub snare: Option<(u16, u8)>,
    /// to bring the song to a common loudness
    pub gain: f32,
}

impl Measured {
    #[cfg(test)]
    pub fn rust(&self) -> String {
        format!(
            "Measured {{ key: {}, fit: {:?}, rows: {}, drums: &{:?}, lead: &{:?}, lead_ins: {}, lead_note: {}, lead_key: {}, kick: {:?}, snare: {:?}, gain: {:?} }}",
            self.key, self.fit, self.rows, self.drums, self.lead, self.lead_ins, self.lead_note, self.lead_key, self.kick, self.snare, self.gain
        )
    }
}

#[cfg(test)]
pub const HEADER: &str = "//! Written by the song survey (`cargo test --release song_survey -- --ignored`).\n//! Do not edit by hand: run the survey again.\n\nuse super::Measured;\n\n";


/// One bundled song.
pub struct Song {
    pub file: &'static str,
    pub title: &'static str,
    pub composer: &'static str,
    // the year, license and source go into MUSIC.md (`music_md`)
    #[cfg_attr(not(test), allow(dead_code))]
    pub year: &'static str,
    #[cfg_attr(not(test), allow(dead_code))]
    pub license: &'static str,
    pub bytes: &'static [u8],
    /// Where the song sits on the journey: 0 opens it, 2 is deep in enemy
    /// space. Chosen by ear and by weight (channels, tempo, mood).
    pub stage: u8,
    /// where it comes from, and where its license is stated
    #[cfg_attr(not(test), allow(dead_code))]
    pub source: &'static str,
}

macro_rules! song {
    ($file:literal, $title:literal, $composer:literal, $year:literal, $license:literal, $stage:literal, $source:literal) => {
        Song {
            file: $file,
            title: $title,
            composer: $composer,
            year: $year,
            license: $license,
            bytes: include_bytes!(concat!("../data/music/", $file)),
            stage: $stage,
            source: $source,
        }
    };
}

/// Every song, in no particular order; `playlist` picks from them.
pub static SONGS: &[Song] = &[
    // Kaiku's own, made from the game's music (`compose` below)
    song!("kaiku-echoes.xm", "Echoes", "Kaiku", "2026", "MIT", 0, "written for Kaiku from its own music (src/songs/compose.rs)"),
    song!("kaiku-far-side.xm", "Far Side", "Kaiku", "2026", "MIT", 2, "written for Kaiku from its own music (src/songs/compose.rs)"),
    // Drozerix, public domain
    song!("drozerix-cabin-fever.xm", "Cabin Fever!", "Drozerix", "2014", "public domain", 0, "https://modarchive.org/index.php?request=view_by_moduleid&query=174833"),
    song!("drozerix-girl-from-mars.xm", "Girl From Mars", "Drozerix", "2012", "public domain", 0, "https://modarchive.org/index.php?request=view_by_moduleid&query=173935"),
    song!("drozerix-key-generators.xm", "Key Generators", "Drozerix", "2013", "public domain", 1, "https://modarchive.org/index.php?request=view_by_moduleid&query=173939"),
    song!("drozerix-reloaded-insanity.xm", "Reloaded Insanity", "Drozerix", "2015", "public domain", 1, "https://modarchive.org/index.php?request=view_by_moduleid&query=177968"),
    song!("drozerix-leisurely-voice.xm", "Leisurely Voice", "Drozerix", "2018", "public domain", 1, "https://modarchive.org/index.php?request=view_by_moduleid&query=183837"),
    song!("drozerix-may-is-4-her.mod", "May is 4 Her", "Drozerix", "2022", "public domain", 0, "https://modarchive.org/index.php?request=view_by_moduleid&query=197296"),
    // Zalza, Back to the chipland (2010), CC BY 4.0
    song!("zalza-back-to-the-chipland.mod", "Back to the Chipland", "Zalza", "1998", "CC BY 4.0", 0, "https://archive.org/details/zalza-back-to-the-chipland-xm-modules"),
    song!("zalza-karatemuffins.xm", "Karatemuffins", "Zalza", "2002", "CC BY 4.0", 0, "https://archive.org/details/zalza-back-to-the-chipland-xm-modules"),
    song!("zalza-leadfreak.xm", "Leadfreak", "Zalza", "1998-2003", "CC BY 4.0", 1, "https://archive.org/details/zalza-back-to-the-chipland-xm-modules"),
    song!("zalza-sid-matic.xm", "Sid Matic", "Zalza", "1999", "CC BY 4.0", 0, "https://archive.org/details/zalza-back-to-the-chipland-xm-modules"),
    song!("zalza-rush.xm", "Rush", "Zalza", "1998-2003", "CC BY 4.0", 1, "https://archive.org/details/zalza-back-to-the-chipland-xm-modules"),
    song!("zalza-tea-drinkers.xm", "Tea Drinkers", "Zalza", "1998-2003", "CC BY 4.0", 1, "https://archive.org/details/zalza-back-to-the-chipland-xm-modules"),
    song!("zalza-pacific-madness.xm", "Pacific Madness", "Zalza", "1998-2003", "CC BY 4.0", 1, "https://archive.org/details/zalza-back-to-the-chipland-xm-modules"),
    song!("zalza-tekilla-groove-ii.xm", "Tekilla Groove II", "Zalza", "1999", "CC BY 4.0", 1, "https://archive.org/details/zalza-back-to-the-chipland-xm-modules"),
    song!("zalza-janne-and-ester.xm", "Janne and Ester", "Zalza", "1998-2003", "CC BY 4.0", 1, "https://archive.org/details/zalza-back-to-the-chipland-xm-modules"),
    song!("zalza-pelles-enhorning.xm", "Pelles Enhorning", "Zalza", "1998-2003", "CC BY 4.0", 1, "https://archive.org/details/zalza-back-to-the-chipland-xm-modules"),
    song!("zalza-wiener-schnitzel.xm", "Wiener Schnitzel", "Zalza", "1998-2003", "CC BY 4.0", 1, "https://archive.org/details/zalza-back-to-the-chipland-xm-modules"),
    song!("zalza-rich-on-jupiter.xm", "Rich on Jupiter", "Zalza", "2003", "CC BY 4.0", 1, "https://archive.org/details/zalza-back-to-the-chipland-xm-modules"),
    song!("zalza-big-momma.xm", "Big Momma", "Zalza", "1998-2003", "CC BY 4.0", 2, "https://archive.org/details/zalza-back-to-the-chipland-xm-modules"),
    song!("zalza-chillout.xm", "Chillout", "Zalza", "1998-2003", "CC BY 4.0", 2, "https://archive.org/details/zalza-back-to-the-chipland-xm-modules"),
    song!("zalza-salvatore-blues.xm", "Salvatore Blues", "Zalza", "1998-2003", "CC BY 4.0", 2, "https://archive.org/details/zalza-back-to-the-chipland-xm-modules"),
    song!("zalza-crusin-sicilia.xm", "Crusin' Sicilia", "Zalza", "2001", "CC BY 4.0", 2, "https://archive.org/details/zalza-back-to-the-chipland-xm-modules"),
    song!("zalza-flybird.xm", "Flybird", "Zalza", "1998-2003", "CC BY 4.0", 2, "https://archive.org/details/zalza-back-to-the-chipland-xm-modules"),
    song!("zalza-goin-sailing.xm", "Goin' Sailing", "Zalza", "1998-2003", "CC BY 4.0", 2, "https://archive.org/details/zalza-back-to-the-chipland-xm-modules"),
    song!("zalza-min-knarkpipa.xm", "Min Knarkpipa", "Zalza", "1999", "CC BY 4.0", 2, "https://archive.org/details/zalza-back-to-the-chipland-xm-modules"),
    song!("zalza-rebels-theme.xm", "Rebels Theme", "Zalza", "2002", "CC BY 4.0", 2, "https://archive.org/details/zalza-back-to-the-chipland-xm-modules"),
    song!("zalza-karleksmums.xm", "Karleksmums", "Zalza", "2003", "CC BY 4.0", 2, "https://archive.org/details/zalza-back-to-the-chipland-xm-modules"),
    song!("zalza-tuborg-heaven.xm", "Tuborg Heaven", "Zalza", "2002", "CC BY 4.0", 2, "https://archive.org/details/zalza-back-to-the-chipland-xm-modules"),
    // K. Jose, CC0
    song!("k-jose-exploring.it", "Exploring", "K. Jose", "2018", "CC0", 0, "https://modarchive.org/index.php?request=view_by_moduleid&query=183052"),
    song!("k-jose-getaway.it", "Getaway", "K. Jose", "2021", "CC0", 0, "https://modarchive.org/index.php?request=view_by_moduleid&query=193053"),
    song!("k-jose-deal-with-it.it", "Deal With It", "K. Jose", "2018", "CC0", 1, "https://modarchive.org/index.php?request=view_by_moduleid&query=182702"),
    song!("k-jose-transmission.it", "Transmission", "K. Jose", "2017", "CC0", 2, "https://modarchive.org/index.php?request=view_by_moduleid&query=182084"),
    // and one or two each from others
    song!("pip-malt-sundae.it", "Sundae", "Pip Malt", "2008", "CC BY 4.0", 0, "https://modarchive.org/index.php?request=view_by_moduleid&query=163209"),
    song!("pip-malt-chipotle.it", "Chipotle", "Pip Malt", "2008", "CC BY 4.0", 1, "https://modarchive.org/index.php?request=view_by_moduleid&query=163359"),
    song!("null1024-doomed-technic-mecha.xm", "Doomed.Technic.Mecha", "null1024", "2008", "CC BY 4.0", 2, "https://modarchive.org/index.php?request=view_by_moduleid&query=160123"),
    song!("fisk0-chiphop.xm", "chiphop/arp. abuse", "fisk0", "2005", "CC BY 4.0", 1, "https://modarchive.org/index.php?request=view_by_moduleid&query=36772"),
    song!("viklund-faraway-love-chip.xm", "Faraway love - Chip!", "Andreas Viklund", "2004", "CC BY 4.0", 1, "https://modarchive.org/index.php?request=view_by_moduleid&query=134905"),
    song!("chips-space-from-chips-r7.mod", "Space from CHiPs R7", "CHiPs", "1993", "CC BY-SA 4.0", 2, "https://modarchive.org/index.php?request=view_by_moduleid&query=179444"),
    song!("souldragon-going-to-battle.xm", "Going to Battle", "SoulDragon", "1996", "CC BY-SA 4.0", 1, "https://modarchive.org/index.php?request=view_by_moduleid&query=167518"),
    song!("djego-flochs-fake-triplets.xm", "Fake triplets", "Djego Flochs", "2025", "CC BY 4.0", 2, "https://modarchive.org/index.php?request=view_by_moduleid&query=210277"),
];

/// The song the journey opens with.
pub const FIRST: &str = "drozerix-cabin-fever.xm";

/// The MUSIC section of the credits roll: each composer and their songs.
pub fn credit_lines() -> Vec<String> {
    let mut out = vec!["MUSIC".to_string(), String::new()];
    let mut composers: Vec<&str> = SONGS.iter().map(|s| s.composer).filter(|&c| c != "Kaiku").collect();
    composers.sort_by_key(|c| (std::cmp::Reverse(SONGS.iter().filter(|s| s.composer == *c).count()), *c));
    composers.dedup();
    for c in composers {
        out.push(c.to_string());
        let mut line = String::new();
        for s in SONGS.iter().filter(|s| s.composer == c) {
            if !line.is_empty() && line.chars().count() + s.title.chars().count() + 3 > 36 {
                out.push(std::mem::take(&mut line));
            }
            if !line.is_empty() {
                line.push_str(" · ");
            }
            line.push_str(s.title);
        }
        out.push(line);
        out.push(String::new());
    }
    out.push("their licenses in MUSIC.md".to_string());
    out
}

/// The music credits: `data/music/MUSIC.md` is this, written by
/// `cargo test write_music_md -- --ignored`.
#[cfg(test)]
pub fn music_md() -> String {
    let link = |l: &str| match l {
        "CC BY 4.0" => "[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)",
        "CC BY-SA 4.0" => "[CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/)",
        "CC0" => "[CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/)",
        "public domain" => "[public domain](https://creativecommons.org/licenses/publicdomain/)",
        _ => "MIT, as the game (LICENSE)",
    };
    let mut out = String::from(
        "# Music in Kaiku\n\n\
         Kaiku plays a tracker song under each sector. The songs are the\n\
         composers' own modules, built into the game whole and played as\n\
         written; the game adds hits on their own kick and snare as you fight.\n\
         One song was changed, as noted below.\n",
    );
    let mut songs: Vec<&Song> = SONGS.iter().collect();
    songs.sort_by_key(|s| (s.composer != "Kaiku", s.composer, s.year, s.title));
    let mut last = "";
    for s in songs {
        if s.composer != last {
            out.push_str(&format!("\n## {}\n\n", s.composer));
            last = s.composer;
        }
        let from = if s.source.starts_with("http") { format!("from <{}>", s.source) } else { s.source.to_string() };
        out.push_str(&format!("- **{}** ({}), {}. `{}`, {from}\n", s.title, s.year, link(s.license), s.file));
        if s.file == FIRST {
            out.push_str("  Changed for Kaiku: its drum notes moved from channel 3 to a fifth\n  channel of their own, so the game can bring the drums in and out.\n");
        }
    }
    out
}

impl Song {
    pub fn measured(&self) -> Option<&'static Measured> {
        measured::MEASURED.iter().find(|(f, _)| *f == self.file).map(|(_, m)| m)
    }
}

/// A run's order of songs, one a sector: the first song, then each stage
/// in a shuffled order (seeded, so a run and its replay sound alike), never
/// one song twice until all have played.
pub fn playlist(seed: u64) -> Vec<usize> {
    let mut s = seed ^ 0x9e37_79b9_7f4a_7c15;
    let mut next = move || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        s
    };
    let first = SONGS.iter().position(|s| s.file == FIRST);
    let mut out: Vec<usize> = first.into_iter().collect();
    for stage in 0..=2 {
        let mut pool: Vec<usize> = (0..SONGS.len()).filter(|&i| SONGS[i].stage == stage && Some(i) != first).collect();
        for i in (1..pool.len()).rev() {
            pool.swap(i, (next() % (i as u64 + 1)) as usize);
        }
        out.extend(pool);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_song_is_measured_and_the_playlist_holds_them_all_once() {
        for s in SONGS {
            assert!(s.measured().is_some(), "{} needs the survey", s.file);
        }
        let p = playlist(7);
        assert_eq!(p.len(), SONGS.len());
        assert_eq!(SONGS[p[0]].file, FIRST);
        let mut sorted = p.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), SONGS.len());
        // the journey goes from the opening songs to the deep ones
        let stages: Vec<u8> = p.iter().map(|&i| SONGS[i].stage).collect();
        assert!(stages.windows(2).all(|w| w[0] <= w[1]), "{stages:?}");
        assert_ne!(playlist(7), playlist(8), "runs differ");
    }

    #[test]
    fn every_bundled_file_is_in_the_list() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/data/music");
        for e in std::fs::read_dir(dir).unwrap() {
            let name = e.unwrap().file_name().into_string().unwrap();
            if [".xm", ".mod", ".it", ".s3m"].iter().any(|x| name.ends_with(x)) {
                assert!(SONGS.iter().any(|s| s.file == name), "{name} is bundled but not listed");
            }
        }
    }

    #[test]
    fn the_music_credits_are_current() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/data/music/MUSIC.md");
        assert_eq!(std::fs::read_to_string(path).unwrap_or_default(), music_md(), "run: cargo test write_music_md -- --ignored");
    }

    #[test]
    #[ignore]
    fn write_music_md() {
        std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/data/music/MUSIC.md"), music_md()).unwrap();
    }

    #[cfg(feature = "sound")]
    #[test]
    fn every_song_loads_and_plays() {
        for s in SONGS {
            let m = xmrs::prelude::Module::load(s.bytes).unwrap_or_else(|e| panic!("{}: {e:?}", s.file));
            let mut p = xmrsplayer::prelude::XmrsPlayer::new(&m, 22_050, 0);
            let loud = (0..22_050 * 2 * 4).filter_map(|_| p.next()).filter(|x| *x != 0).count();
            assert!(loud > 1000, "{} makes sound", s.file);
        }
    }

    /// Measures every song and writes `src/songs/measured.rs`.
    #[cfg(feature = "sound")]
    #[test]
    #[ignore]
    fn song_survey() {
        let mut out = String::from(HEADER);
        out.push_str("pub static MEASURED: &[(&str, Measured)] = &[\n");
        let mut files: Vec<&Song> = SONGS.iter().collect();
        files.sort_by_key(|s| s.file);
        for s in files {
            let m = survey::measure(s.bytes);
            println!("{:40} {m:?}", s.file);
            out.push_str(&format!("    ({:?}, {}),\n", s.file, m.rust()));
        }
        out.push_str("];\n");
        std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/src/songs/measured.rs"), out).unwrap();
    }
}

#[cfg(all(test, feature = "sound"))]
mod survey {
    //! How a song is measured: it is played through once, every note on
    //! every channel noted with its instrument, and its sound kept for the key.
    use super::Measured;
    use std::sync::{Arc, Mutex};
    use xmrs::prelude::*;
    use xmrsplayer::prelude::*;

    const SR: u32 = 22_050;

    #[derive(Default)]
    struct Notes {
        /// (channel, instrument, tracker note 0..120)
        hits: Vec<(u8, u16, u8)>,
        /// (speed, bpm) at every row, for the tempo
        clock: Vec<(usize, usize)>,
    }

    struct Watch(Arc<Mutex<Notes>>);

    impl PlayerObserver for Watch {
        fn on_row(&mut self, ctx: &RowContext<'_>) {
            let row = ctx.module.row_at(ctx.song, ctx.pattern, ctx.row);
            let mut n = self.0.lock().unwrap();
            n.clock.push((ctx.tempo, ctx.bpm));
            for (ch, (cell, ins)) in row.iter().enumerate() {
                if let (CellEvent::NoteOn { pitch, .. }, Some(ins)) = (&cell.event, ins) {
                    n.hits.push((ch as u8, *ins as u16, pitch.value()));
                }
            }
        }
    }

    /// Krumhansl-Kessler key profiles.
    const MAJOR: [f32; 12] = [6.35, 2.23, 3.48, 2.33, 4.38, 4.09, 2.52, 5.19, 2.39, 3.66, 2.29, 2.88];
    const MINOR: [f32; 12] = [6.33, 2.68, 3.52, 5.38, 2.60, 3.53, 2.54, 4.75, 3.98, 2.69, 3.34, 3.17];

    fn corr(a: &[f32; 12], b: &[f32; 12]) -> f32 {
        let ma = a.iter().sum::<f32>() / 12.0;
        let mb = b.iter().sum::<f32>() / 12.0;
        let (mut n, mut da, mut db) = (0.0, 0.0, 0.0);
        for i in 0..12 {
            n += (a[i] - ma) * (b[i] - mb);
            da += (a[i] - ma).powi(2);
            db += (b[i] - mb).powi(2);
        }
        n / (da * db).sqrt().max(1e-9)
    }

    /// The best key for a pitch-class weighting (index 0 = C): the tonic of
    /// its minor (a major key gives its relative minor) as semitones from A,
    /// folded to -6..=5, and how well it fits.
    pub fn best_key(pc: &[f32; 12]) -> (i8, f32) {
        let mut best = (0i8, f32::MIN);
        for root in 0..12 {
            for (minor, prof) in [(false, &MAJOR), (true, &MINOR)] {
                let mut rolled = [0.0; 12];
                for i in 0..12 {
                    rolled[(i + root) % 12] = prof[i];
                }
                let c = corr(pc, &rolled);
                if c > best.1 {
                    let minor_tonic = if minor { root } else { (root + 9) % 12 };
                    // semitones above A (A = 9 from C)
                    let k = ((minor_tonic as i32 - 9).rem_euclid(12) + 6) % 12 - 6;
                    best = (k as i8, c);
                }
            }
        }
        best
    }

    /// Pitch classes of a sound, from Goertzel filters on every semitone
    /// from A1 to A6.
    fn chroma(x: &[f32]) -> [f32; 12] {
        let n = 4096;
        let win: Vec<f32> = (0..n).map(|i| 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / n as f32).cos()).collect();
        let coeffs: Vec<(usize, f32)> = (0..61)
            .map(|k| {
                let f = 55.0 * 2f32.powf(k as f32 / 12.0);
                ((k + 9) % 12, 2.0 * (std::f32::consts::TAU * f / SR as f32).cos())
            })
            .collect();
        let mut pc = [0.0f32; 12];
        let mut at = 0;
        while at + n <= x.len() {
            for &(class, c) in &coeffs {
                let (mut s1, mut s2) = (0.0f32, 0.0f32);
                for i in 0..n {
                    let s = x[at + i] * win[i] + c * s1 - s2;
                    s2 = s1;
                    s1 = s;
                }
                pc[class] += s1 * s1 + s2 * s2 - c * s1 * s2;
            }
            at += n;
        }
        pc
    }

    fn mono(s: &Sample) -> Vec<f32> {
        match &s.data {
            Some(SampleDataType::Mono8(d)) => d.iter().map(|&v| v as f32 / 128.0).collect(),
            Some(SampleDataType::Mono16(d)) => d.iter().map(|&v| v as f32 / 32768.0).collect(),
            Some(SampleDataType::Stereo8(d)) => d.chunks(2).map(|c| c[0] as f32 / 128.0).collect(),
            Some(SampleDataType::Stereo16(d)) => d.chunks(2).map(|c| c[0] as f32 / 32768.0).collect(),
            Some(SampleDataType::StereoFloat(d)) => d.chunks(2).map(|c| c[0]).collect(),
            None => vec![],
        }
    }

    /// The instrument's first sample: is it a one-shot (a drum), and how
    /// bright is it (zero crossings per sample)?
    fn shape(m: &Module, ins: u16) -> Option<(bool, f32)> {
        let InstrumentType::Default(d) = &m.instrument.get(ins as usize)?.instr_type else { return None };
        let s = d.sample.iter().flatten().next()?;
        let x = mono(s);
        if x.is_empty() {
            return None;
        }
        let head = &x[..x.len().min(4000)];
        let zc = head.windows(2).filter(|w| (w[0] < 0.0) != (w[1] < 0.0)).count() as f32 / head.len() as f32;
        Some((s.loop_flag == LoopType::No, zc))
    }

    fn most_common(xs: impl Iterator<Item = u8>) -> u8 {
        let mut c = [0u32; 256];
        for x in xs {
            c[x as usize] += 1;
        }
        (0..256).max_by_key(|&i| c[i]).unwrap() as u8
    }

    pub fn measure(bytes: &[u8]) -> Measured {
        let m = Module::load(bytes).unwrap();
        let notes = Arc::new(Mutex::new(Notes::default()));
        let mut p = XmrsPlayer::new(&m, SR, 0);
        p.set_max_loop_count(1);
        p.add_observer(Box::new(Watch(notes.clone())));
        let mut x = Vec::new();
        while let (Some(l), Some(r)) = (p.next(), p.next()) {
            x.push((l as f32 + r as f32) / 65536.0);
            if x.len() > SR as usize * 600 {
                break;
            }
        }
        let n = notes.lock().unwrap();
        let rms = (x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32).sqrt();
        let (key, fit) = best_key(&chroma(&x));

        // the tempo: the most common speed and bpm; four rows a beat, or
        // eight when that would be faster than 200 beats a minute
        let mut clocks = n.clock.clone();
        clocks.sort();
        let clock = clocks
            .chunk_by(|a, b| a == b)
            .max_by_key(|c| c.len())
            .map(|c| c[0])
            .unwrap_or((6, 125));
        let beat = clock.1 as f32 * 6.0 / clock.0.max(1) as f32;
        let rows = if beat > 200.0 { 2 } else { 1 };

        // instruments: one-shots are drums, the rest play notes
        let mut inst: Vec<u16> = n.hits.iter().map(|h| h.1).collect();
        inst.sort();
        inst.dedup();
        let shapes: Vec<(u16, bool, f32)> = inst.iter().filter_map(|&i| shape(&m, i).map(|(o, z)| (i, o, z))).collect();
        let is_drum = |i: u16| shapes.iter().any(|s| s.0 == i && s.1);
        let channels = m.get_num_channels();
        let mut drums = vec![];
        for ch in 0..channels as u8 {
            let on: Vec<_> = n.hits.iter().filter(|h| h.0 == ch).collect();
            if !on.is_empty() && on.iter().filter(|h| is_drum(h.1)).count() * 10 > on.len() * 6 {
                drums.push(ch);
            }
        }
        // the kick is the darkest drum, the snare the most played of the rest
        let drum_ins: Vec<&(u16, bool, f32)> = shapes.iter().filter(|s| s.1).collect();
        let played = |i: u16| n.hits.iter().filter(|h| h.1 == i).count();
        let note_of = |i: u16| most_common(n.hits.iter().filter(|h| h.1 == i).map(|h| h.2));
        let kick = drum_ins.iter().filter(|s| played(s.0) >= 8).min_by(|a, b| a.2.total_cmp(&b.2)).map(|s| (s.0, note_of(s.0)));
        let snare = drum_ins
            .iter()
            .filter(|s| Some(s.0) != kick.map(|k| k.0) && played(s.0) >= 8)
            .max_by_key(|s| played(s.0))
            .map(|s| (s.0, note_of(s.0)));

        // the lead: of the instruments that play notes (a tenth of them at
        // least), the one that plays highest
        let tonal: Vec<u16> = shapes.iter().filter(|s| !s.1).map(|s| s.0).collect();
        let total: usize = n.hits.iter().filter(|h| tonal.contains(&h.1)).count();
        let mean = |i: u16| {
            let v: Vec<f32> = n.hits.iter().filter(|h| h.1 == i).map(|h| h.2 as f32).collect();
            v.iter().sum::<f32>() / v.len().max(1) as f32
        };
        let lead_ins = tonal.iter().copied().filter(|&i| played(i) * 10 >= total).max_by(|&a, &b| mean(a).total_cmp(&mean(b)));
        let lead: Vec<u8> = match lead_ins {
            Some(li) => (0..channels as u8)
                .filter(|&ch| {
                    let on = n.hits.iter().filter(|h| h.0 == ch).count();
                    on > 0 && n.hits.iter().filter(|h| h.0 == ch && h.1 == li).count() * 2 > on
                })
                .collect(),
            None => vec![],
        };
        // the lead's own key, in its note names: the effects and the theme
        // play its notes, so they agree with it whatever its tuning
        let (lead_note, lead_key) = match lead_ins {
            Some(li) => {
                let mut pc = [0.0f32; 12];
                let ns: Vec<u8> = n.hits.iter().filter(|h| h.1 == li).map(|h| h.2).collect();
                for &v in &ns {
                    pc[v as usize % 12] += 1.0;
                }
                let mut sorted = ns.clone();
                sorted.sort();
                (sorted[sorted.len() / 2], best_key(&pc).0)
            }
            None => (48, key),
        };

        Measured {
            key,
            fit: (fit * 100.0).round() / 100.0,
            rows,
            drums: drums.leak(),
            lead: lead.leak(),
            lead_ins: lead_ins.unwrap_or(u16::MAX),
            lead_note,
            lead_key,
            kick,
            snare,
            gain: ((0.12 / rms.max(1e-4)).clamp(0.3, 3.0) * 100.0).round() / 100.0,
        }
    }
}
