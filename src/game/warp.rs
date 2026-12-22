//! Rift maws: creatures of the deep void, neither side's, that tear space
//! around them. A maw drifts through the tunnel pulling everything toward its
//! core; if it swallows the ship, space folds and the ship is flung ahead
//! along the sector: past part of the war, but with the gates that much
//! sooner. Shoot it down to fly on in your own time.

use super::Aabb;

/// The core's radius, and how far the pull reaches, in dots.
pub const CORE: f32 = 6.0;
pub const REACH: f32 = 72.0;
/// How hard it pulls at its core, in dots per second; it fades to nothing at
/// the edge of its reach. Less than the ship's own speed: you can always
/// fly clear, but not idle.
const PULL: f32 = 62.0;
const DRIFT: f32 = 11.0;
const HP: u8 = 10;
pub const POINTS: u32 = 800;
/// The fold: how long it lasts, and how many seconds of the sector it skips.
pub const WARP_TIME: f32 = 1.4;
pub const WARP_SKIP: f32 = 12.0;

#[derive(Clone, Debug)]
pub struct Maw {
    /// its core's centre, in dots
    pub x: f32,
    pub y: f32,
    base_y: f32,
    pub age: f32,
    pub hp: u8,
    pub flash: f32,
    /// shot down, swallowed the ship, or drifted off
    pub done: bool,
}

impl Maw {
    pub fn new(x: f32, y: f32) -> Maw {
        Maw { x, y, base_y: y, age: 0.0, hp: HP, flash: 0.0, done: false }
    }

    pub fn update(&mut self, dt: f32, h: f32, speed: f32) {
        self.age += dt;
        self.flash = (self.flash - dt).max(0.0);
        self.x -= DRIFT * speed * dt;
        self.y = (self.base_y + (self.age * 0.7).sin() * 8.0).clamp(CORE, (h - CORE).max(CORE));
        if self.x + REACH * 0.3 < 0.0 {
            self.done = true;
        }
    }

    /// Where something at `p` is pulled, in dots per second.
    pub fn pull(&self, p: (f32, f32)) -> (f32, f32) {
        let (dx, dy) = (self.x - p.0, self.y - p.1);
        let d = (dx * dx + dy * dy).sqrt();
        if !(0.01..REACH).contains(&d) {
            return (0.0, 0.0);
        }
        let k = PULL * (1.0 - d / REACH).sqrt();
        (dx / d * k, dy / d * k)
    }

    /// The core, for shots and for swallowing.
    pub fn aabb(&self) -> Aabb {
        Aabb::new(self.x - CORE, self.y - CORE, self.x + CORE, self.y + CORE)
    }

    /// A shot hits; true when that one kills it.
    pub fn hit(&mut self, damage: u8) -> bool {
        self.hp = self.hp.saturating_sub(damage);
        self.flash = 0.08;
        if self.hp == 0 {
            self.done = true;
        }
        self.hp == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_maw_pulls_harder_near_its_core_and_not_at_all_out_of_reach() {
        let m = Maw::new(100.0, 40.0);
        let near = m.pull((90.0, 40.0)).0;
        let far = m.pull((50.0, 40.0)).0;
        assert!(near > far && far > 0.0, "{near} vs {far}");
        assert_eq!(m.pull((10.0, 40.0)), (0.0, 0.0));
        assert!(near < 80.0, "the ship (80 dots a second) can always fly clear");
    }

    #[test]
    fn a_maw_can_be_shot_down() {
        let mut m = Maw::new(100.0, 40.0);
        assert!(!m.hit(4) && !m.hit(4) && m.hit(2) && m.done);
    }
}
