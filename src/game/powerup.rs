//! Power-up pods: capsules drifting through the tunnel, each carrying a word.
//! Type the word to claim the power-up; shoot the pod and it's gone. The words
//! follow a typing tutor's curve: home row first, then the top row, the bottom
//! row, then long words across the whole board.

use super::rng::Rng;
use super::Aabb;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
/// In the order the panel shows them.
pub enum PowerUp {
    Spread,
    Rapid,
    Shield,
    Bomb,
    Drone,
    Slow,
    /// heavy bolts that punch through what they kill
    Laser,
    /// homing missiles from the wings while the gun fires
    Missile,
    /// drops and shield cells fly to the ship
    Magnet,
}

/// How many kinds of power-up there are.
pub const KINDS: usize = 9;

/// The armory: the word that buys each power-up (no two start with the same
/// letter) and its price in capsules, in the panel's order.
pub const SHELF: [(&str, u8); KINDS] = [("fork", 2), ("rush", 2), ("wall", 3), ("nova", 2), ("duo", 3), ("slow", 2), ("beam", 4), ("hunt", 4), ("pull", 2)];
/// The most capsules the ship can hold.
pub const CAPSULES: u8 = 8;
/// Typing ids for the shelf, clear of every echo's and pod's.
pub const SHELF_ID: u32 = 1 << 30;

/// One power-up on the armory's shelf, bought by typing its word.
#[derive(Clone, Debug)]
pub struct Shelf {
    pub kind: PowerUp,
    pub progress: usize,
    pub locked: bool,
    /// affordable: its word can be typed
    pub open: bool,
}

impl Shelf {
    pub fn all() -> Vec<Shelf> {
        ALL.iter().map(|&kind| Shelf { kind, progress: 0, locked: false, open: false }).collect()
    }

    pub fn word(&self) -> &'static str {
        SHELF[self.kind.index()].0
    }

    pub fn cost(&self) -> u8 {
        SHELF[self.kind.index()].1
    }

    pub fn next_letter(&self) -> Option<char> {
        self.word().chars().nth(self.progress)
    }

    pub fn key(&mut self, c: char) -> bool {
        if self.next_letter() == Some(c) {
            self.progress += 1;
            true
        } else {
            false
        }
    }
}

/// Every kind, in order.
pub const ALL: [PowerUp; KINDS] =
    [PowerUp::Spread, PowerUp::Rapid, PowerUp::Shield, PowerUp::Bomb, PowerUp::Drone, PowerUp::Slow, PowerUp::Laser, PowerUp::Missile, PowerUp::Magnet];

impl PowerUp {
    pub fn index(self) -> usize {
        self as usize
    }

    pub fn name(self) -> &'static str {
        ["spread shot", "rapid fire", "shield", "smart bomb", "drone", "slow time", "laser", "missiles", "magnet"][self.index()]
    }
}

/// Words for a sector: its keyboard level from `data/words.txt`.
pub fn words(sector: u32) -> Vec<&'static str> {
    let level = match sector {
        0 | 1 => "home",
        2 => "top",
        3 => "bottom",
        _ => "all",
    };
    let mut current = "";
    let mut out = Vec::new();
    for line in include_str!("../../data/words.txt").lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            current = name;
        } else if current == level {
            out.push(line);
        }
    }
    out
}

/// Pod sprite size in dots (4×3 half-block pixels).
pub const POD_W: f32 = 8.0;
pub const POD_H: f32 = 6.0;
/// How far a pod hovers up and down where it hangs, in dots.
const POD_HOVER: f32 = 1.5;
/// Shots a pod survives: enough to notice and ease off the trigger.
pub const POD_HP: u8 = 3;

#[derive(Clone, Debug)]
pub struct Pod {
    pub id: u32,
    pub kind: PowerUp,
    pub word: &'static str,
    pub progress: usize,
    pub locked: bool,
    pub flash: f32,
    pub x: f32,
    pub y: f32,
    base_y: f32,
    age: f32,
    /// hits it can still take before it's lost
    pub hp: u8,
    /// claimed, shot or drifted off
    pub done: bool,
}

impl Pod {
    pub fn new(id: u32, kind: PowerUp, word: &'static str, x: f32, y: f32) -> Pod {
        Pod { id, kind, word, progress: 0, locked: false, flash: 0.0, x, y, base_y: y, age: 0.0, hp: POD_HP, done: false }
    }

    pub fn next_letter(&self) -> Option<char> {
        self.word.chars().nth(self.progress)
    }

    /// Feeds one typed letter; returns true if it was the right one.
    pub fn key(&mut self, c: char) -> bool {
        if self.next_letter() == Some(c) {
            self.progress += 1;
            true
        } else {
            self.flash = 0.15;
            false
        }
    }

    /// A shot hits it; returns true when that one breaks it.
    pub fn shot(&mut self) -> bool {
        self.hp = self.hp.saturating_sub(1);
        self.flash = 0.1;
        if self.hp == 0 {
            self.done = true;
        }
        self.done
    }

    pub fn claimed(&self) -> bool {
        self.progress == self.word.len()
    }

    pub fn aabb(&self) -> Aabb {
        Aabb::new(self.x, self.y, self.x + POD_W, self.y + POD_H)
    }

    /// `speed` is the tunnel's pace: pods drift with it.
    /// Ages it and hovers it; `world` is how far the tunnel moved (dots):
    /// a pod hangs where it is in the tunnel and passes with it.
    pub fn update(&mut self, dt: f32, h: f32, world: f32) {
        self.age += dt;
        self.flash = (self.flash - dt).max(0.0);
        self.x -= world;
        self.y = (self.base_y + (self.age * 1.6).sin() * POD_HOVER).clamp(0.0, (h - POD_H).max(0.0));
        if self.x + POD_W < 0.0 {
            self.done = true;
        }
    }
}

/// Seconds between pods, and which power-ups come how often.
const EVERY: (f32, f32) = (14.0, 21.0);
const WEIGHTS: [(PowerUp, f32); KINDS] = [
    (PowerUp::Spread, 1.0),
    (PowerUp::Rapid, 1.0),
    (PowerUp::Shield, 1.4),
    (PowerUp::Bomb, 0.9),
    (PowerUp::Drone, 0.7),
    (PowerUp::Slow, 0.6),
    (PowerUp::Laser, 0.8),
    (PowerUp::Missile, 0.7),
    (PowerUp::Magnet, 0.6),
];

#[derive(Clone, Debug)]
pub struct PodSpawner {
    next: f32,
    next_id: u32,
}

impl Default for PodSpawner {
    fn default() -> PodSpawner {
        PodSpawner { next: 6.0, next_id: 1 }
    }
}

impl PodSpawner {
    /// Spawns a pod when it's time. `taken` are the letters live typing targets
    /// want next: the pod's word starts with none of them.
    pub fn update(&mut self, dt: f32, w: f32, h: f32, sector: u32, taken: &[char], rng: &mut Rng) -> Option<Pod> {
        self.next -= dt;
        if self.next > 0.0 {
            return None;
        }
        self.next = rng.range(EVERY.0, EVERY.1);
        let pool: Vec<&str> = words(sector).into_iter().filter(|w| !w.chars().next().is_some_and(|c| taken.contains(&c))).collect();
        if pool.is_empty() {
            return None;
        }
        let word = pool[(rng.unit() * pool.len() as f32) as usize % pool.len()];
        let total: f32 = WEIGHTS.iter().map(|w| w.1).sum();
        let mut roll = rng.unit() * total;
        let kind = WEIGHTS.iter().find(|(_, wt)| {
            roll -= wt;
            roll <= 0.0
        });
        let kind = kind.map_or(PowerUp::Shield, |k| k.0);
        let y = rng.range(4.0, (h - POD_H - 8.0).max(5.0));
        self.next_id += 1;
        log::info!("pod {kind:?} {word:?}");
        Some(Pod::new(10_000 + self.next_id, kind, word, w + 2.0, y))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOME: &str = "asdfghjkl";
    const TOP: &str = "qwertyuiop";

    #[test]
    fn words_follow_the_keyboard_rows() {
        assert!(words(1).iter().all(|w| w.chars().all(|c| HOME.contains(c))), "sector 1: home row only");
        assert!(words(2).iter().all(|w| w.chars().all(|c| HOME.contains(c) || TOP.contains(c))), "sector 2: plus the top row");
        assert!(words(3).iter().any(|w| w.chars().any(|c| "zxcvbnm".contains(c))));
        assert!(words(9).iter().all(|w| w.len() >= 9), "then long words");
    }

    #[test]
    fn a_pod_never_shares_a_first_letter_with_a_live_target() {
        let mut s = PodSpawner::default();
        let mut rng = Rng::new(3);
        for _ in 0..50 {
            s.next = 0.0;
            let taken = ['s', 'd', 'f', 'g'];
            if let Some(p) = s.update(0.1, 160.0, 72.0, 1, &taken, &mut rng) {
                assert!(!taken.contains(&p.word.chars().next().unwrap()), "{}", p.word);
            }
        }
    }

    #[test]
    fn typing_the_word_claims_the_pod() {
        let mut p = Pod::new(1, PowerUp::Rapid, "flask", 50.0, 10.0);
        for c in "flasx".chars() {
            p.key(c);
        }
        assert!(!p.claimed());
        p.key('k');
        assert!(p.claimed());
    }
}

/// Seconds slow time lasts, and how slow the war runs meanwhile.
pub const SLOW_TIME: f32 = 8.0;
pub const SLOW_FACTOR: f32 = 0.45;
pub const MAX_BOMBS: u8 = 3;
/// How long a shield power-up's barrier lasts; it draws itself round the
/// ship over the first `BARRIER_RISE`, and blinks for the last
/// `BARRIER_BLINK` before it goes.
pub const BARRIER_TIME: f32 = 6.0;
pub const BARRIER_RISE: f32 = 0.6;
pub const BARRIER_BLINK: f32 = 1.5;

/// Spread comes in two levels: a second one claimed widens the fan to five
/// shots.
pub const MAX_LEVEL: u8 = 2;
/// Drones: each one claimed joins the formation, up to four.
pub const MAX_DRONES: usize = 4;
/// Where each drone flies, from the ship's top-left, in dots: above, below,
/// then further out and a little behind.
const STATIONS: [(f32, f32); MAX_DRONES] = [(4.0, -10.0), (4.0, super::ship::SHIP_H + 6.0), (-8.0, -20.0), (-8.0, super::ship::SHIP_H + 16.0)];
/// Shield lost, in all, before the newest power-up is knocked loose: a
/// bullet and a half, or a ram. The lost one tumbles away and can be caught
/// again.
pub const WEAR: f32 = 0.35;
/// Seconds between missile pairs while the gun fires.
pub const MISSILE_EVERY: f32 = 0.8;
/// How near a drop must be for the magnet to pull it in, in dots.
pub const MAGNET_REACH: f32 = 80.0;

/// An escort drone: flies its station in the formation round the ship and
/// fires forward, with the ship's own weapons.
#[derive(Clone, Debug)]
pub struct Drone {
    pub x: f32,
    pub y: f32,
    slot: usize,
    cooldown: f32,
}

impl Drone {
    pub fn new(x: f32, y: f32, slot: usize) -> Drone {
        Drone { x, y, slot: slot.min(MAX_DRONES - 1), cooldown: 0.0 }
    }

    /// Follows its station by the ship, inside the field `h` dots high;
    /// returns true when it fires, every `every` seconds.
    pub fn update(&mut self, dt: f32, ship: (f32, f32), h: f32, every: f32) -> bool {
        let (sx, sy) = STATIONS[self.slot];
        let (tx, ty) = (ship.0 + sx, (ship.1 + sy).clamp(0.0, (h - 4.0).max(0.0)));
        self.x += (tx - self.x) * (6.0 * dt).min(1.0);
        self.y += (ty - self.y) * (6.0 * dt).min(1.0);
        self.cooldown -= dt;
        if self.cooldown <= 0.0 {
            self.cooldown = every;
            return true;
        }
        false
    }
}

/// What the ship has. Weapon power-ups stack; damage wears them off, newest
/// first, and losing a life costs the newest too, never all of them.
#[derive(Clone, Debug, Default)]
pub struct Powers {
    /// 0 (one shot), 1 (three), 2 (five)
    pub spread: u8,
    pub rapid: bool,
    pub laser: bool,
    pub missiles: bool,
    pub magnet: bool,
    pub drones: Vec<Drone>,
    pub bombs: u8,
    /// seconds of slow time left
    pub slow: f32,
    /// seconds the shield icon stays lit after a refill
    pub shield_glow: f32,
    /// seconds left of the barrier, the ring of dots a shield power-up
    /// raises round the ship: nothing gets through it while it lasts
    pub barrier: f32,
    /// shield lost since a power-up was last knocked loose
    pub wear: f32,
    /// seconds until the next missile pair
    pub missile_in: f32,
    stack: Vec<PowerUp>,
}

impl Powers {
    /// Lit icons in the panel, in `PowerUp` order.
    pub fn owned(&self) -> [bool; KINDS] {
        [
            self.spread > 0,
            self.rapid,
            self.shield_glow > 0.0 || self.barrier > 0.0,
            self.bombs > 0,
            !self.drones.is_empty(),
            self.slow > 0.0,
            self.laser,
            self.missiles,
            self.magnet,
        ]
    }

    /// Weapon power-ups held, a level counting once per level.
    pub fn held(&self) -> usize {
        self.stack.len()
    }

    /// Takes a claimed power-up. Shield refills are the caller's (the ship's).
    pub fn take(&mut self, kind: PowerUp, ship: (f32, f32)) {
        let gained = match kind {
            PowerUp::Spread if self.spread < MAX_LEVEL => {
                self.spread += 1;
                true
            }
            PowerUp::Drone if self.drones.len() < MAX_DRONES => {
                let slot = self.drones.len();
                self.drones.push(Drone::new(ship.0, ship.1, slot));
                true
            }
            PowerUp::Rapid => !std::mem::replace(&mut self.rapid, true),
            PowerUp::Laser => !std::mem::replace(&mut self.laser, true),
            PowerUp::Missile => !std::mem::replace(&mut self.missiles, true),
            PowerUp::Magnet => !std::mem::replace(&mut self.magnet, true),
            PowerUp::Bomb => {
                self.bombs = (self.bombs + 1).min(MAX_BOMBS);
                false
            }
            PowerUp::Slow => {
                self.slow = SLOW_TIME;
                false
            }
            PowerUp::Shield => {
                self.shield_glow = 1.5;
                self.barrier = BARRIER_TIME;
                false
            }
            _ => false,
        };
        if gained {
            self.stack.push(kind);
        } else if let Some(i) = self.stack.iter().rposition(|&k| k == kind) {
            // one already held, claimed again: it counts as the newest
            let k = self.stack.remove(i);
            self.stack.push(k);
        }
    }

    /// The newest weapon power-up goes (a life lost, or worn off by damage).
    pub fn lose_one(&mut self) -> Option<PowerUp> {
        let kind = self.stack.pop()?;
        match kind {
            PowerUp::Spread => self.spread = self.spread.saturating_sub(1),
            PowerUp::Rapid => self.rapid = false,
            PowerUp::Laser => self.laser = false,
            PowerUp::Missile => self.missiles = false,
            PowerUp::Magnet => self.magnet = false,
            PowerUp::Drone => {
                self.drones.pop();
            }
            _ => {}
        }
        Some(kind)
    }

    /// Shield lost to a hit wears on what the ship carries: every `WEAR` of
    /// it knocks the newest power-up loose, which is returned.
    pub fn wear(&mut self, damage: f32) -> Option<PowerUp> {
        if self.stack.is_empty() {
            self.wear = 0.0;
            return None;
        }
        self.wear += damage;
        if self.wear + 1e-4 < WEAR {
            return None;
        }
        self.wear = 0.0;
        self.lose_one()
    }

    pub fn tick(&mut self, dt: f32) {
        self.slow = (self.slow - dt).max(0.0);
        self.shield_glow = (self.shield_glow - dt).max(0.0);
        self.barrier = (self.barrier - dt).max(0.0);
        self.missile_in = (self.missile_in - dt).max(0.0);
    }
}

#[cfg(test)]
mod power_tests {
    use super::*;

    #[test]
    fn a_lost_life_costs_only_the_newest_weapon() {
        let mut p = Powers::default();
        p.take(PowerUp::Spread, (0.0, 0.0));
        p.take(PowerUp::Drone, (0.0, 0.0));
        p.take(PowerUp::Bomb, (0.0, 0.0));
        assert_eq!(p.lose_one(), Some(PowerUp::Drone));
        assert!(p.spread == 1 && p.drones.is_empty() && p.bombs == 1, "bombs and older weapons stay");
        assert_eq!(p.owned(), [true, false, false, true, false, false, false, false, false]);
    }

    #[test]
    fn spread_goes_up_a_level_drones_up_to_four_and_they_come_down_one_at_a_time() {
        let mut p = Powers::default();
        for _ in 0..3 {
            p.take(PowerUp::Spread, (0.0, 0.0));
        }
        for _ in 0..5 {
            p.take(PowerUp::Drone, (0.0, 0.0));
        }
        assert_eq!((p.spread, p.drones.len(), p.held()), (2, 4, 6), "two spread levels, four drones, no more");
        assert_eq!(p.lose_one(), Some(PowerUp::Drone));
        assert_eq!(p.lose_one(), Some(PowerUp::Drone));
        assert_eq!((p.spread, p.drones.len()), (2, 2), "the newest go first");
    }

    #[test]
    fn each_drone_flies_its_own_station() {
        let mut p = Powers::default();
        for _ in 0..4 {
            p.take(PowerUp::Drone, (50.0, 40.0));
        }
        for _ in 0..120 {
            for d in &mut p.drones {
                d.update(1.0 / 60.0, (50.0, 40.0), 100.0, 0.3);
            }
        }
        let at: Vec<(i32, i32)> = p.drones.iter().map(|d| (d.x.round() as i32, d.y.round() as i32)).collect();
        let mut uniq = at.clone();
        uniq.sort();
        uniq.dedup();
        assert_eq!(uniq.len(), 4, "no two drones on top of each other: {at:?}");
    }

    #[test]
    fn damage_wears_power_ups_off_newest_first() {
        let mut p = Powers::default();
        p.take(PowerUp::Laser, (0.0, 0.0));
        p.take(PowerUp::Magnet, (0.0, 0.0));
        assert_eq!(p.wear(0.25), None, "one bullet: nothing yet");
        assert_eq!(p.wear(0.25), Some(PowerUp::Magnet), "the second knocks the newest loose");
        assert_eq!(p.wear(0.5), Some(PowerUp::Laser), "a ram is enough on its own");
        assert_eq!(p.wear(0.5), None, "nothing left to lose");
        assert_eq!(p.wear, 0.0, "and no wear is banked for later");
        p.take(PowerUp::Laser, (0.0, 0.0));
        p.take(PowerUp::Bomb, (0.0, 0.0));
        assert!(p.wear(0.5).is_some() && p.bombs == 1, "bombs never wear off");
    }
}

/// What a destroyed ship can leave behind.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Loot {
    /// one of the power-ups
    Power(PowerUp),
    /// one segment of shield back
    Cell,
    /// a capsule for the armory
    Capsule,
}

/// One segment of the ten in the shield bar.
pub const CELL: f32 = 0.1;

/// Something a destroyed ship left behind: no word, the pilot flies into it.
/// It drifts with the tunnel until collected or gone.
#[derive(Clone, Debug)]
pub struct Drop {
    pub kind: Loot,
    pub x: f32,
    pub y: f32,
    base_y: f32,
    age: f32,
    /// a power-up knocked off the ship tumbles away at first, and can't be
    /// caught again until it settles
    vx: f32,
    vy: f32,
    pub wait: f32,
    pub done: bool,
}

/// Drop size in dots (3×3 half-block pixels), and how far one hovers.
pub const DROP_SIZE: f32 = 6.0;
const DROP_HOVER: f32 = 1.0;
/// What drops: weighted toward bombs and weapons; a full shield is rare,
/// since shield cells come on their own.
const DROP_WEIGHTS: [(PowerUp, f32); KINDS] = [
    (PowerUp::Shield, 0.5),
    (PowerUp::Bomb, 1.2),
    (PowerUp::Spread, 1.0),
    (PowerUp::Rapid, 1.0),
    (PowerUp::Drone, 0.5),
    (PowerUp::Slow, 0.4),
    (PowerUp::Laser, 0.8),
    (PowerUp::Missile, 0.6),
    (PowerUp::Magnet, 0.5),
];

impl Drop {
    /// Maybe a power-up where a ship died, by its chance.
    pub fn roll(chance: f32, x: f32, y: f32, rng: &mut Rng) -> Option<Drop> {
        if rng.unit() >= chance {
            return None;
        }
        let total: f32 = DROP_WEIGHTS.iter().map(|w| w.1).sum();
        let mut roll = rng.unit() * total;
        let kind = DROP_WEIGHTS.iter().find(|(_, wt)| {
            roll -= wt;
            roll <= 0.0
        });
        Some(Drop::at(Loot::Power(kind.map_or(PowerUp::Shield, |k| k.0)), x, y))
    }

    /// `roll`, on a level where a power-up that isn't a shield comes as one
    /// by chance `shields`.
    pub fn roll_for(shields: f32, chance: f32, x: f32, y: f32, rng: &mut Rng) -> Option<Drop> {
        let mut d = Drop::roll(chance, x, y, rng)?;
        if shields > 0.0 && matches!(d.kind, Loot::Power(k) if k != PowerUp::Shield) && rng.unit() < shields {
            d.kind = Loot::Power(PowerUp::Shield);
        }
        Some(d)
    }

    /// A capsule for the armory, where a ship died.
    pub fn capsule(x: f32, y: f32) -> Drop {
        Drop::at(Loot::Capsule, x, y)
    }

    /// Maybe a shield cell where a ship died, by its chance.
    pub fn roll_cell(chance: f32, x: f32, y: f32, rng: &mut Rng) -> Option<Drop> {
        (rng.unit() < chance).then(|| Drop::at(Loot::Cell, x, y))
    }

    pub fn at(kind: Loot, x: f32, y: f32) -> Drop {
        let (x, y) = (x - DROP_SIZE / 2.0, y - DROP_SIZE / 2.0);
        Drop { kind, x, y, base_y: y, age: 0.0, vx: 0.0, vy: 0.0, wait: 0.0, done: false }
    }

    /// A power-up knocked off the ship at `(x, y)`: it tumbles off ahead and
    /// to one side, then drifts back with the tunnel, there to be caught.
    pub fn knocked(kind: PowerUp, x: f32, y: f32, rng: &mut Rng) -> Drop {
        let mut d = Drop::at(Loot::Power(kind), x, y);
        d.vx = rng.range(40.0, 60.0);
        d.vy = if rng.unit() < 0.5 { -1.0 } else { 1.0 } * rng.range(25.0, 45.0);
        d.wait = 0.9;
        d
    }

    /// Whether the pilot can pick it up yet.
    pub fn ready(&self) -> bool {
        self.wait <= 0.0
    }

    /// The magnet draws it toward `to` at `speed` dots per second.
    pub fn pull(&mut self, to: (f32, f32), speed: f32, dt: f32) {
        let (cx, cy) = (self.x + DROP_SIZE / 2.0, self.y + DROP_SIZE / 2.0);
        let (dx, dy) = (to.0 - cx, to.1 - cy);
        let d = (dx * dx + dy * dy).sqrt().max(0.001);
        let step = (speed * dt).min(d);
        self.x += dx / d * step;
        self.y += dy / d * step;
        self.base_y = self.y;
    }

    /// A little bigger than the sprite: easy to grab on the fly.
    pub fn aabb(&self) -> Aabb {
        Aabb::new(self.x - 2.0, self.y - 2.0, self.x + DROP_SIZE + 2.0, self.y + DROP_SIZE + 2.0)
    }

    /// `world` is how far the tunnel moved (dots): once its tumble settles,
    /// a drop hangs where it is in the tunnel and passes with it.
    pub fn update(&mut self, dt: f32, h: f32, world: f32) {
        self.age += dt;
        self.wait = (self.wait - dt).max(0.0);
        // a tumble slows to a drift
        self.x += self.vx * dt;
        self.base_y = (self.base_y + self.vy * dt).clamp(0.0, (h - DROP_SIZE).max(0.0));
        let k = (2.5 * dt).min(1.0);
        self.vx -= self.vx * k;
        self.vy -= self.vy * k;
        self.x -= world;
        self.y = (self.base_y + (self.age * 2.4).sin() * DROP_HOVER).clamp(0.0, (h - DROP_SIZE).max(0.0));
        if self.x + DROP_SIZE < 0.0 {
            self.done = true;
        }
    }
}

#[cfg(test)]
mod drop_tests {
    use super::*;

    #[test]
    fn a_carrier_always_drops_and_a_scout_rarely_does() {
        let mut rng = Rng::new(2);
        assert!((0..50).all(|_| Drop::roll(1.0, 50.0, 20.0, &mut rng).is_some()));
        let scouts = (0..1000).filter(|_| Drop::roll(0.04, 50.0, 20.0, &mut rng).is_some()).count();
        assert!((15..80).contains(&scouts), "{scouts} in 1000");
    }
}
