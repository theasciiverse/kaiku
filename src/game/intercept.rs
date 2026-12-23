//! Intercepts: the enemy's own signals, a word on a ship, typed back at it
//! to sink it. Typing is the second gun, the one that never overheats. Each
//! right letter flies at the ship; when the last one lands the ship is sunk:
//! it burns, smokes and falls, and blows up on the rock, wrecking whatever
//! it falls on. A signal is scrambled far off and clears as the ship comes
//! near, so to read it you let it close in.

use super::enemy::{Enemy, Kind};
use super::rng::Rng;

/// Word ids for intercepts, clear of echoes, pods and the shelf.
pub const FIRST_ID: u32 = 2_000_000;
/// A signal is clear within this many dots of the ship, and fully scrambled
/// beyond `FAR`.
pub const NEAR: f32 = 60.0;
pub const FAR: f32 = 170.0;
/// How fast a typed letter flies at its ship, dots a second.
pub const LETTER_SPEED: f32 = 340.0;
/// At most this many of the lighter ships carry a signal at once (the
/// warships and ironclads always do).
pub const MAX_LIGHT: usize = 4;
/// A sunk ship pays this much over its points.
pub const SINK_BONUS: f32 = 1.5;
/// A wreck falls with this pull, dots a second a second.
const GRAVITY: f32 = 70.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tier {
    Short,
    Medium,
    Long,
}

impl Tier {
    fn name(self) -> &'static str {
        match self {
            Tier::Short => "short",
            Tier::Medium => "medium",
            Tier::Long => "long",
        }
    }
}

/// What kind of signal a kind of ship carries, and how often; none for the
/// small fry, so the field doesn't drown in words.
pub fn carries(kind: Kind) -> Option<(Tier, f32)> {
    match kind {
        Kind::Ironclad | Kind::Carrier | Kind::Cruiser | Kind::Dreadnought => Some((Tier::Long, 1.0)),
        Kind::Lancer | Kind::Minelayer | Kind::Catcher | Kind::Jammer => Some((Tier::Medium, 0.6)),
        Kind::Gunship | Kind::Interceptor | Kind::Lander | Kind::Puffer | Kind::Sparker | Kind::Pylon => Some((Tier::Short, 0.5)),
        _ => None,
    }
}

/// The letters a typist has met by sector `n`, as in `words.txt`.
fn letters(sector: u32) -> &'static str {
    match sector {
        0 | 1 => "asdfghjkl",
        2 => "asdfghjklqwertyuiop",
        _ => "abcdefghijklmnopqrstuvwxyz",
    }
}

/// The signals of a tier a sector can use: those made of letters met by
/// then, or, if there are too few, any of the tier.
pub fn words(tier: Tier, sector: u32) -> Vec<&'static str> {
    let mut current = "";
    let mut all = Vec::new();
    for line in include_str!("../../data/intercepts.txt").lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            current = name;
        } else if current == tier.name() {
            all.push(line);
        }
    }
    let met = letters(sector);
    let fit: Vec<&str> = all.iter().copied().filter(|w| w.chars().all(|c| met.contains(c))).collect();
    if fit.len() >= 3 { fit } else { all }
}

/// A signal on a ship.
#[derive(Clone, Debug)]
pub struct Signal {
    pub id: u32,
    pub text: &'static str,
    pub progress: usize,
    pub locked: bool,
    /// seconds of red after a wrong letter
    pub flash: f32,
}

impl Signal {
    /// A signal for a ship of `tier` in `sector`, never starting with a
    /// letter in `taken`; none if every word would clash.
    pub fn pick(id: u32, tier: Tier, sector: u32, taken: &[char], rng: &mut Rng) -> Option<Signal> {
        let free: Vec<&str> = words(tier, sector).into_iter().filter(|w| w.chars().next().is_some_and(|c| !taken.contains(&c))).collect();
        if free.is_empty() {
            return None;
        }
        let text = free[(rng.unit() * free.len() as f32) as usize % free.len()];
        Some(Signal { id, text, progress: 0, locked: false, flash: 0.0 })
    }

    pub fn done(&self) -> bool {
        self.progress >= self.text.len()
    }

    pub fn next_letter(&self) -> Option<char> {
        self.text[self.progress..].chars().next()
    }
}

/// How clear a ship's signal is to the ship's receiver: 1 near, 0 far.
pub fn clarity(ship: (f32, f32), at: (f32, f32)) -> f32 {
    let d = (ship.0 - at.0).hypot(ship.1 - at.1);
    (1.0 - (d - NEAR) / (FAR - NEAR)).clamp(0.0, 1.0)
}

/// A typed letter on its way to its ship.
#[derive(Clone, Debug)]
pub struct Letter {
    pub c: char,
    pub x: f32,
    pub y: f32,
    /// the signal it was typed into
    pub id: u32,
    /// the last letter: it sinks the ship when it lands
    pub last: bool,
}

impl Letter {
    /// Flies toward `to`; true once there.
    pub fn fly(&mut self, to: (f32, f32), dt: f32) -> bool {
        let (dx, dy) = (to.0 - self.x, to.1 - self.y);
        let d = dx.hypot(dy);
        let step = LETTER_SPEED * dt;
        if d <= step + 2.0 {
            (self.x, self.y) = to;
            return true;
        }
        self.x += dx / d * step;
        self.y += dy / d * step;
        false
    }
}

/// A sunk ship, burning and falling until it hits the rock.
#[derive(Clone, Debug)]
pub struct Wreck {
    /// the ship as it was, for its look
    pub ship: Enemy,
    pub vx: f32,
    pub vy: f32,
    pub age: f32,
    /// it has hit the rock (or the bottom of open space): the game blows it up
    pub down: bool,
}

impl Wreck {
    pub fn new(ship: Enemy, rng: &mut Rng) -> Wreck {
        // knocked back a little, and a little up first, then down it goes
        Wreck { ship, vx: rng.range(-6.0, 10.0), vy: rng.range(-18.0, -6.0), age: 0.0, down: false }
    }

    /// Falls; `floor` is where the rock starts under it (or the field's
    /// bottom), `world` how far the tunnel moved.
    pub fn update(&mut self, dt: f32, floor: f32, world: f32) {
        self.age += dt;
        self.vy += GRAVITY * dt;
        self.ship.x += self.vx * dt - world;
        self.ship.y += self.vy * dt;
        let (_, h) = self.ship.kind.size();
        if self.ship.y + h >= floor {
            self.ship.y = floor - h;
            self.down = true;
        }
    }

    pub fn center(&self) -> (f32, f32) {
        self.ship.aabb().center()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sector_uses_the_letters_met_by_then() {
        for w in words(Tier::Short, 1) {
            assert!(w.chars().all(|c| "asdfghjkl".contains(c)), "{w}");
        }
        assert!(words(Tier::Long, 1).len() >= 10, "too few home-row long words: any will do");
        assert!(words(Tier::Medium, 5).iter().any(|w| w.contains('v')));
    }

    #[test]
    fn a_signal_never_starts_with_a_taken_letter() {
        let mut rng = Rng::new(3);
        let taken: Vec<char> = "abcdefghijklmnopqrstuvwxy".chars().collect();
        for _ in 0..20 {
            if let Some(s) = Signal::pick(1, Tier::Short, 5, &taken, &mut rng) {
                assert!(s.text.starts_with('z'), "{}", s.text);
            }
        }
        let all: Vec<char> = ('a'..='z').collect();
        assert!(Signal::pick(1, Tier::Short, 5, &all, &mut rng).is_none());
    }

    #[test]
    fn a_signal_clears_as_the_ship_comes_near() {
        assert_eq!(clarity((0.0, 0.0), (40.0, 0.0)), 1.0);
        assert_eq!(clarity((0.0, 0.0), (200.0, 0.0)), 0.0);
        let mid = clarity((0.0, 0.0), (115.0, 0.0));
        assert!(mid > 0.3 && mid < 0.7, "{mid}");
    }

    #[test]
    fn a_letter_flies_to_its_ship() {
        let mut l = Letter { c: 'a', x: 0.0, y: 0.0, id: 1, last: false };
        let mut ticks = 0;
        while !l.fly((100.0, 20.0), 1.0 / 60.0) {
            ticks += 1;
        }
        assert!(ticks < 25, "{ticks}");
    }
}
