//! The player's ship. Positions are in Braille dots (2 per cell across, 4 down);
//! the sprite is half-block pixels of 2×2 dots.

use super::Aabb;
use crate::input::Controls;

/// Sprite size in dots (9×5 half-block pixels).
pub const SHIP_W: f32 = 18.0;
pub const SHIP_H: f32 = 10.0;
/// Dots per second. A dot is about square on a 1:2 cell, so one speed serves both axes.
const SPEED: f32 = 80.0;
/// Shield lost per hit: a bullet takes a quarter, a ram half.
pub const BULLET_DAMAGE: f32 = 0.25;
pub const RAM_DAMAGE: f32 = 0.5;
/// Grace after a shield hit, so one burst isn't four hits at once.
const HIT_GRACE: f32 = 0.4;
/// Invulnerable after losing a life (respawn in place).
const RESPAWN_GRACE: f32 = 2.0;

/// The dash: a short burst of speed, invulnerable while it lasts, then a
/// cooldown before the next.
pub const DASH_TIME: f32 = 0.32;
pub const DASH_COOLDOWN: f32 = 1.5;
const DASH_SPEED: f32 = 2.6;

/// The gun's heat: holding the trigger heats it this share a second (the
/// game adjusts it by what the ship carries and the level; rapid fire heats
/// it no faster). Ease off the trigger and it soon cools, fast. Hold on
/// until it overheats and the gun locks, venting slowly, until it has
/// cooled right down.
pub const HEAT_RATE: f32 = 0.15;
/// Heat a shot at the plain gun's pace adds.
#[cfg(test)]
pub const HEAT_SHOT: f32 = HEAT_RATE * 0.11;
/// Cooling while the trigger rests, a share a second, once it has rested this long.
pub const HEAT_COOL: f32 = 1.1;
const COOL_AFTER: f32 = 0.15;
/// Venting after an overheat: slower, and all the way down.
pub const HEAT_VENT: f32 = 0.4;

/// What a hit cost.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hit {
    Shield,
    Life,
    Dead,
}

#[derive(Clone, Debug)]
pub struct Ship {
    /// top-left corner, in dots
    pub x: f32,
    pub y: f32,
    pub shield: f32,
    pub lives: u8,
    /// seconds of invulnerability left
    pub grace: f32,
    /// seconds of dash left, its heading, and seconds until the next is ready
    pub dash: f32,
    dash_dir: (f32, f32),
    pub dash_cool: f32,
    cooldown: f32,
    /// the gun's heat, 0 to 1
    pub heat: f32,
    /// overheated: the gun is locked while it vents
    pub overheated: bool,
    /// seconds since the gun last fired
    rested: f32,
}

impl Ship {
    pub fn new(h: f32) -> Ship {
        Ship { x: 8.0, y: (h - SHIP_H) / 2.0, shield: 1.0, lives: 3, grace: 0.0, dash: 0.0, dash_dir: (1.0, 0.0), dash_cool: 0.0, cooldown: 0.0, heat: 0.0, overheated: false, rested: 0.0 }
    }

    /// Moves within the field; returns true when the gun fires this tick, at
    /// most once every `interval` seconds, each shot adding `heat` to it.
    pub fn update(&mut self, c: &Controls, dt: f32, w: f32, h: f32, interval: f32, heat: f32) -> bool {
        let (mut dx, mut dy) = (c.dx.clamp(-1.0, 1.0), c.dy.clamp(-1.0, 1.0));
        // never faster on the diagonal than straight
        let len = (dx * dx + dy * dy).sqrt();
        if len > 1.0 {
            dx /= len;
            dy /= len;
        }
        if self.dash > 0.0 {
            // the dash holds its heading at full burst, whatever the stick says
            (dx, dy) = (self.dash_dir.0 * DASH_SPEED, self.dash_dir.1 * DASH_SPEED);
            self.dash = (self.dash - dt).max(0.0);
        }
        self.dash_cool = (self.dash_cool - dt).max(0.0);
        self.x += dx * SPEED * dt;
        self.y += dy * SPEED * dt;
        self.clamp(w, h);
        self.grace = (self.grace - dt).max(0.0);
        self.cooldown -= dt;
        self.rested += dt;
        if self.overheated {
            self.heat = (self.heat - HEAT_VENT * dt).max(0.0);
            self.overheated = self.heat > 0.0;
        } else if self.rested >= COOL_AFTER {
            self.heat = (self.heat - HEAT_COOL * dt).max(0.0);
        }
        if c.fire && self.cooldown <= 0.0 && !self.overheated {
            self.cooldown = interval;
            self.rested = 0.0;
            self.heat += heat;
            if self.heat >= 1.0 {
                (self.heat, self.overheated) = (1.0, true);
            }
            return true;
        }
        false
    }

    /// Starts a dash the way the controls point (forward if they point
    /// nowhere), if one is ready; returns true if it started.
    pub fn start_dash(&mut self, c: &Controls) -> bool {
        if self.dash_cool > 0.0 {
            return false;
        }
        let (dx, dy) = (c.dx.clamp(-1.0, 1.0), c.dy.clamp(-1.0, 1.0));
        let len = (dx * dx + dy * dy).sqrt();
        self.dash_dir = if len < 0.2 { (1.0, 0.0) } else { (dx / len, dy / len) };
        self.dash = DASH_TIME;
        self.dash_cool = DASH_COOLDOWN;
        // invulnerable for the burst: dash through a bullet or a beam
        self.grace = self.grace.max(DASH_TIME);
        true
    }

    pub fn clamp(&mut self, w: f32, h: f32) {
        self.x = self.x.clamp(0.0, (w - SHIP_W).max(0.0));
        self.y = self.y.clamp(0.0, (h - SHIP_H).max(0.0));
    }

    /// The hitbox: the cockpit and body, much smaller than the sprite.
    pub fn aabb(&self) -> Aabb {
        Aabb::new(self.x + 6.0, self.y + 3.0, self.x + 14.0, self.y + 7.0)
    }

    pub fn center(&self) -> (f32, f32) {
        (self.x + SHIP_W / 2.0, self.y + SHIP_H / 2.0)
    }

    /// Takes a hit unless in grace. The shield absorbs hits; once it is empty the
    /// next hit costs a life, and the ship respawns in place with a full shield.
    pub fn hit(&mut self, damage: f32) -> Option<Hit> {
        if self.grace > 0.0 {
            return None;
        }
        if self.shield > 0.0 {
            self.shield = (self.shield - damage).max(0.0);
            self.grace = HIT_GRACE;
            return Some(Hit::Shield);
        }
        self.lives = self.lives.saturating_sub(1);
        if self.lives == 0 {
            return Some(Hit::Dead);
        }
        self.shield = 1.0;
        self.grace = RESPAWN_GRACE;
        Some(Hit::Life)
    }

    /// Where shots leave the ship.
    pub fn nose(&self) -> (f32, f32) {
        (self.x + SHIP_W, self.y + SHIP_H / 2.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shield_takes_hits_then_lives_go() {
        let mut s = Ship::new(40.0);
        for _ in 0..4 {
            assert_eq!(s.hit(BULLET_DAMAGE), Some(Hit::Shield));
            s.grace = 0.0;
        }
        assert_eq!(s.shield, 0.0);
        assert_eq!(s.hit(BULLET_DAMAGE), Some(Hit::Life), "an empty shield: the next hit costs a life");
        assert_eq!((s.lives, s.shield), (2, 1.0), "respawn in place, shield full");
        assert_eq!(s.hit(BULLET_DAMAGE), None, "invulnerable after respawning");
    }

    #[test]
    fn the_last_life_ends_the_run() {
        let mut s = Ship::new(40.0);
        s.lives = 1;
        s.shield = 0.0;
        assert_eq!(s.hit(RAM_DAMAGE), Some(Hit::Dead));
    }

    #[test]
    fn a_dash_bursts_the_way_you_steer_shields_you_and_cools_down() {
        let mut s = Ship::new(80.0);
        s.x = 50.0;
        let up = Controls { dx: 0.0, dy: -1.0, fire: false };
        assert!(s.start_dash(&up));
        assert!(s.hit(BULLET_DAMAGE).is_none(), "invulnerable while dashing");
        let y = s.y;
        s.update(&Controls::default(), 0.1, 200.0, 80.0, 0.1, HEAT_SHOT);
        assert!(y - s.y > SPEED * 0.1 * 2.0, "fast, and still going up with the stick let go");
        assert!(!s.start_dash(&up), "cooling down");
        s.update(&Controls::default(), DASH_COOLDOWN, 200.0, 80.0, 0.1, HEAT_SHOT);
        assert!(s.start_dash(&Controls::default()), "ready again; with no steer it goes forward");
        assert_eq!(s.dash_dir, (1.0, 0.0));
    }

    #[test]
    fn the_gun_heats_and_cools_fast_if_rested_but_overheated_it_locks_until_cold() {
        let fire = Controls { fire: true, ..Controls::default() };
        let rest = Controls::default();
        let mut s = Ship::new(40.0);
        let dt = 1.0 / 60.0;
        let mut shots = 0;
        let mut t = 0.0;
        while !s.overheated {
            shots += usize::from(s.update(&fire, dt, 100.0, 40.0, 0.11, HEAT_SHOT));
            t += dt;
        }
        assert!((6.0..7.5).contains(&t), "about seven seconds of fire: {t}");
        assert_eq!(shots, (1.0 / HEAT_SHOT).ceil() as usize);
        // locked while it vents, whatever the trigger says
        let mut locked = 0.0;
        while s.overheated {
            if s.heat > 0.1 {
                assert!(!s.update(&fire, dt, 100.0, 40.0, 0.11, HEAT_SHOT));
            } else {
                s.update(&rest, dt, 100.0, 40.0, 0.11, HEAT_SHOT);
            }
            locked += dt;
        }
        assert!(locked > 2.0 && s.heat == 0.0, "vented right down: {locked}");
        // rested short of it, the same heat goes much sooner
        s.heat = 0.95;
        let mut cooled = 0.0;
        while s.heat > 0.0 {
            s.update(&rest, dt, 100.0, 40.0, 0.11, HEAT_SHOT);
            cooled += dt;
        }
        assert!(cooled < locked * 0.7, "rested {cooled} s, vented {locked} s");
    }
}
