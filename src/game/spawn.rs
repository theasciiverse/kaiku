//! When and what the war sends through the tunnel: a paced random script whose
//! menu grows sector by sector. Sector 1 is scouts, gunships, skirmishes and
//! interceptors; from sector 2 mines, lancers, jammers and cruisers join; from
//! sector 3 carriers, and from sector 4 dreadnoughts (outside the boss
//! sectors). Each sector also runs a little faster than the last.

use super::enemy::{Enemy, Kind, Rank, Side};
use super::rng::Rng;

/// Never more ships than this at once (a carrier's launches aside).
const MAX_ENEMIES: usize = 16;
/// Seconds until the pace within a sector reaches its fastest.
const RAMP: f32 = 60.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Wave {
    Scouts,
    Gunship,
    Skirmish,
    Interceptors,
    Mines,
    Lancer,
    Jammer,
    Carrier,
    Cruiser,
    Dreadnought,
    /// a line of wall crawlers, only where the tunnel has walls
    Crawlers,
}

impl Wave {
    /// How often it comes, and from which sector on.
    fn weight(self, level: u32, elapsed: f32) -> f32 {
        let (from, weight) = match self {
            Wave::Scouts => (1, 3.0),
            Wave::Gunship => (1, 1.6),
            Wave::Skirmish if elapsed >= 20.0 => (1, 0.9),
            Wave::Interceptors if elapsed >= 15.0 => (1, 1.0),
            Wave::Mines => (2, 1.0),
            Wave::Crawlers => (2, 1.2),
            Wave::Lancer => (2, 0.8),
            // jammers come while the echoes are about
            Wave::Jammer if (8.0..45.0).contains(&elapsed) => (2, 0.7),
            Wave::Carrier if elapsed >= 10.0 => (3, 0.5),
            Wave::Cruiser if elapsed >= 12.0 => (2, 0.6),
            // the boss sectors have their flagship instead
            Wave::Dreadnought if elapsed >= 16.0 && !level.is_multiple_of(super::BOSS_EVERY) => (4, 0.6),
            _ => return 0.0,
        };
        if level >= from {
            weight
        } else {
            0.0
        }
    }

    fn big(self) -> bool {
        matches!(self, Wave::Carrier | Wave::Cruiser | Wave::Dreadnought)
    }

    /// How many times it may come in a sector: the big ships are rare.
    fn limit(self, level: u32) -> usize {
        match self {
            Wave::Jammer | Wave::Carrier | Wave::Dreadnought => 1,
            Wave::Cruiser if level >= 4 => 2,
            Wave::Cruiser => 1,
            _ => usize::MAX,
        }
    }
}

const WAVES: [Wave; 11] = [
    Wave::Scouts,
    Wave::Gunship,
    Wave::Skirmish,
    Wave::Interceptors,
    Wave::Mines,
    Wave::Lancer,
    Wave::Jammer,
    Wave::Carrier,
    Wave::Cruiser,
    Wave::Dreadnought,
    Wave::Crawlers,
];

#[derive(Clone, Debug)]
pub struct Spawner {
    next: f32,
    pub elapsed: f32,
    sent: Vec<Wave>,
    /// the tunnel has walls, for crawlers to crawl on
    pub walls: bool,
    /// the easier levels: time between waves times this, and the war's size
    /// and seasoning counted from this many sectors back
    pub gap: f32,
    pub back: u32,
}

impl Default for Spawner {
    fn default() -> Spawner {
        Spawner { next: 1.5, elapsed: 0.0, sent: Vec::new(), walls: true, gap: 1.0, back: 0 }
    }
}

impl Spawner {
    /// `level` is the sector number: it decides the menu and the pace.
    pub fn update(&mut self, dt: f32, w: f32, h: f32, level: u32, rng: &mut Rng, enemies: &mut Vec<Enemy>) {
        let walls = self.walls;
        self.elapsed += dt;
        self.next -= dt;
        if self.next > 0.0 || enemies.len() >= MAX_ENEMIES {
            return;
        }
        let pace = (self.elapsed / RAMP).min(1.0);
        let faster = (1.0 - 0.06 * level.saturating_sub(1) as f32).max(0.7);
        self.next = rng.range(2.4, 4.0) * (1.0 - 0.45 * pace) * faster * self.gap;
        // what comes is the sector's; how many, and how seasoned, the level's
        let war = level.saturating_sub(self.back).max(1);
        let menu: Vec<(Wave, f32)> = WAVES
            .iter()
            .filter(|w| self.sent.iter().filter(|s| *s == *w).count() < w.limit(level))
            // never two big ships at once
            .filter(|w| !(w.big() && enemies.iter().any(|e| e.kind.big())))
            .filter(|w| walls || **w != Wave::Crawlers)
            .map(|&w| (w, w.weight(level, self.elapsed)))
            .filter(|(_, wt)| *wt > 0.0)
            .collect();
        let total: f32 = menu.iter().map(|m| m.1).sum();
        let mut roll = rng.unit() * total;
        let Some(&(wave, _)) = menu.iter().find(|(_, wt)| {
            roll -= wt;
            roll <= 0.0
        }) else {
            return;
        };
        self.sent.push(wave);
        log::debug!("wave {wave:?} at {:.0}s", self.elapsed);
        let from = enemies.len();
        send(wave, w, h, war, rng, enemies);
        // further on, more of them are veterans and elites, and more of
        // them shielded
        for e in &mut enemies[from..] {
            let ranked = e.clone().ranked(Rank::roll(war, rng));
            let shield = ranked.shield_for(war, rng);
            *e = ranked.shielded(shield);
        }
    }
}

fn send(wave: Wave, w: f32, h: f32, level: u32, rng: &mut Rng, enemies: &mut Vec<Enemy>) {
    // waves grow further on
    let more = (level.saturating_sub(1) / 2) as usize;
    let side = if rng.unit() < 0.5 { Side::Amber } else { Side::Jade };
    let row = |rng: &mut Rng, size: f32| rng.range(2.0, (h - size - 2.0).max(3.0));
    match wave {
        Wave::Scouts => {
            // a snaking line
            let n = 4 + more + (rng.unit() * 3.0) as usize;
            let y = rng.range(8.0, (h - 14.0).max(9.0));
            for i in 0..n {
                enemies.push(Enemy::scout(side, w + 2.0 + i as f32 * 14.0, y, i as f32 * 0.6, rng));
            }
        }
        Wave::Gunship => {
            let (y, hold) = (row(rng, 10.0), rng.range(w * 0.55, w * 0.85));
            enemies.push(Enemy::gunship(side, w + 2.0, y, hold, rng));
        }
        Wave::Skirmish => {
            // one gunship of each side, high and low, firing at each other
            let (top, low) = (rng.range(0.0, h * 0.3), rng.range(h * 0.6, (h - 10.0).max(h * 0.6)));
            enemies.push(Enemy::gunship(side, w + 2.0, top, rng.range(w * 0.6, w * 0.8), rng));
            enemies.push(Enemy::gunship(side.other(), w + 12.0, low, rng.range(w * 0.6, w * 0.8), rng));
        }
        Wave::Interceptors => {
            for i in 0..2 + more.min(2) + (rng.unit() * 2.0) as usize {
                let (y, hold) = (row(rng, 6.0), rng.range(w * 0.55, w * 0.8));
                enemies.push(Enemy::of(Kind::Interceptor, side, w + 2.0 + i as f32 * 30.0, y, hold, rng));
            }
        }
        Wave::Crawlers => {
            // a line along the ceiling or the floor; the game holds them to the rock
            let ceiling = rng.unit() < 0.5;
            for i in 0..2 + more.min(2) + (rng.unit() * 2.0) as usize {
                let mut e = Enemy::of(Kind::Crawler, side, w + 2.0 + i as f32 * 14.0, if ceiling { 0.0 } else { h - 6.0 }, 0.0, rng);
                e.ceiling = ceiling;
                enemies.push(e);
            }
        }
        Wave::Mines => {
            // a loose field across the tunnel
            for i in 0..4 + more + (rng.unit() * 3.0) as usize {
                let y = row(rng, 6.0);
                enemies.push(Enemy::of(Kind::Mine, side, w + 2.0 + i as f32 * 18.0 + rng.range(0.0, 10.0), y, 0.0, rng));
            }
        }
        Wave::Lancer => {
            let (y, hold) = (row(rng, 8.0), rng.range(w * 0.78, w * 0.9));
            enemies.push(Enemy::of(Kind::Lancer, side, w + 2.0, y, hold, rng));
        }
        Wave::Jammer => {
            // high or low, out of the main stream
            let y = if rng.unit() < 0.5 { 2.0 } else { (h - 12.0).max(2.0) };
            enemies.push(Enemy::of(Kind::Jammer, side, w + 2.0, y, rng.range(w * 0.65, w * 0.85), rng));
        }
        Wave::Carrier => {
            let y = rng.range(h * 0.2, (h * 0.8 - 16.0).max(h * 0.2));
            enemies.push(Enemy::of(Kind::Carrier, side, w + 2.0, y, 0.0, rng));
        }
        Wave::Cruiser => {
            let (y, hold) = (row(rng, 14.0), rng.range(w * 0.6, w * 0.78));
            enemies.push(Enemy::of(Kind::Cruiser, side, w + 2.0, y, hold, rng));
        }
        Wave::Dreadnought => {
            // through the middle: room above and below to slip past it
            let y = rng.range(h * 0.3, (h * 0.7 - 18.0).max(h * 0.3));
            enemies.push(Enemy::of(Kind::Dreadnought, side, w + 2.0, y, 0.0, rng));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(level: u32, seed: u64) -> Vec<Kind> {
        let mut s = Spawner::default();
        let mut rng = Rng::new(seed);
        let mut seen = Vec::new();
        for _ in 0..60 * 58 {
            let mut enemies = Vec::new();
            s.update(1.0 / 60.0, 200.0, 80.0, level, &mut rng, &mut enemies);
            seen.extend(enemies.iter().map(|e| e.kind));
        }
        seen
    }

    #[test]
    fn the_menu_grows_sector_by_sector() {
        let one: Vec<Kind> = (0..6).flat_map(|seed| kinds(1, seed)).collect();
        assert!(!one.iter().any(|k| matches!(k, Kind::Mine | Kind::Lancer | Kind::Jammer | Kind::Carrier)), "sector 1 stays simple");
        let three: Vec<Kind> = (0..6).flat_map(|seed| kinds(3, seed)).collect();
        for k in [Kind::Mine, Kind::Lancer, Kind::Jammer, Kind::Carrier] {
            assert!(three.contains(&k), "{k:?} by sector 3");
        }
    }

    #[test]
    fn crawlers_come_only_where_there_are_walls() {
        let walled: Vec<Kind> = (0..6).flat_map(|seed| kinds(2, seed)).collect();
        assert!(walled.contains(&Kind::Crawler));
        let mut s = Spawner { walls: false, ..Spawner::default() };
        let mut rng = Rng::new(1);
        for _ in 0..60 * 58 {
            let mut enemies = Vec::new();
            s.update(1.0 / 60.0, 200.0, 80.0, 2, &mut rng, &mut enemies);
            assert!(enemies.iter().all(|e| e.kind != Kind::Crawler), "not in open space");
        }
    }

    #[test]
    fn jammers_and_carriers_come_once_a_sector() {
        for seed in 0..6 {
            let k = kinds(5, seed);
            assert!(k.iter().filter(|k| **k == Kind::Jammer).count() <= 1);
            assert!(k.iter().filter(|k| **k == Kind::Carrier).count() <= 1);
            assert!(k.iter().filter(|k| **k == Kind::Dreadnought).count() <= 1);
            assert!(k.iter().filter(|k| **k == Kind::Cruiser).count() <= 2);
        }
    }

    #[test]
    fn cruisers_from_sector_two_dreadnoughts_from_four_but_not_in_a_boss_sector() {
        let seen = |level: u32, k: Kind| (0..12).any(|seed| kinds(level, seed).contains(&k));
        assert!(!seen(1, Kind::Cruiser) && seen(2, Kind::Cruiser));
        assert!(!seen(3, Kind::Dreadnought), "sector 3 has its flagship");
        assert!(seen(4, Kind::Dreadnought) && seen(5, Kind::Dreadnought));
        assert!(!seen(6, Kind::Dreadnought));
    }
}
