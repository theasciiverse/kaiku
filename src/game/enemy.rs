//! Ships of the two warring sides. They fly in from the right, hunt the player
//! and fight each other. Positions and sizes are in dots.

use super::rng::Rng;
use super::Aabb;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    Amber,
    Jade,
}

impl Side {
    pub fn other(self) -> Side {
        match self {
            Side::Amber => Side::Jade,
            Side::Jade => Side::Amber,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// small, fast, flies through in snaking lines
    Scout,
    /// holds position on the right and fires
    Gunship,
    /// lines up on the player's row, flashes, then dashes straight at it
    Interceptor,
    /// drifts with the tunnel; destroyed, it bursts into shrapnel
    Mine,
    /// holds on the right and fires a telegraphed beam along its row
    Lancer,
    /// scrambles every echo in range while it lives; it never fires
    Jammer,
    /// a capital ship: crosses slowly, fires fans, launches scouts
    Carrier,
    /// a heavy cruiser: holds the right in a slow sweep, firing both its
    /// turrets at once, then a fan from its prow, turn about
    Cruiser,
    /// a battleship the length of a third of the tunnel: crosses slowly,
    /// rippling fire from six turrets down its hull, then a warned beam
    /// from its prow. A bomb only dents it.
    Dreadnought,
    /// a fleet's flagship, the boss of every third sector: holds the right,
    /// sweeps up and down, and works through bursts, barrages, a beam and
    /// launches, faster once badly hurt. The gates wait until it falls.
    Flagship,
    /// a little legged thing clinging to the tunnel's ceiling or floor,
    /// crawling along it (over the spires too) and firing up or down at you
    Crawler,
}

impl Kind {
    /// Sprite size in dots (half-block pixels are 2×2 dots).
    pub fn size(self) -> (f32, f32) {
        match self {
            Kind::Scout => (10.0, 6.0),
            Kind::Gunship => (14.0, 10.0),
            Kind::Interceptor => (12.0, 6.0),
            Kind::Mine => (6.0, 6.0),
            Kind::Crawler => (8.0, 6.0),
            Kind::Lancer => (14.0, 8.0),
            Kind::Jammer => (12.0, 10.0),
            Kind::Carrier => (32.0, 16.0),
            Kind::Cruiser => (32.0, 14.0),
            Kind::Dreadnought => (60.0, 18.0),
            Kind::Flagship => (48.0, 24.0),
        }
    }

    fn hp(self) -> u8 {
        match self {
            Kind::Scout => 1,
            Kind::Gunship => 4,
            Kind::Interceptor => 2,
            Kind::Mine | Kind::Crawler => 2,
            Kind::Lancer => 4,
            Kind::Jammer => 6,
            Kind::Carrier => 30,
            Kind::Cruiser => 16,
            Kind::Dreadnought => 48,
            Kind::Flagship => 80,
        }
    }

    /// The chance a kill leaves a power-up behind: bigger ships, better odds.
    pub fn drop_chance(self) -> f32 {
        match self {
            Kind::Scout => 0.02,
            Kind::Interceptor => 0.04,
            Kind::Mine | Kind::Crawler => 0.04,
            Kind::Gunship => 0.08,
            Kind::Lancer => 0.1,
            Kind::Jammer => 0.25,
            Kind::Cruiser => 0.45,
            Kind::Carrier | Kind::Dreadnought | Kind::Flagship => 1.0,
        }
    }

    /// The chance a kill leaves a shield cell: one in twenty-five for small
    /// ships, about one in twelve for the bigger ones, always for a carrier.
    /// Capsules for the armory a ship leaves: the whole part always, the
    /// rest as a chance.
    pub fn capsules(self) -> f32 {
        match self {
            Kind::Scout | Kind::Mine => 0.03,
            Kind::Interceptor | Kind::Crawler => 0.05,
            Kind::Gunship => 0.1,
            Kind::Lancer => 0.12,
            Kind::Jammer => 0.3,
            Kind::Carrier | Kind::Cruiser => 1.0,
            Kind::Dreadnought => 2.0,
            Kind::Flagship => 3.0,
        }
    }

    pub fn cell_chance(self) -> f32 {
        match self {
            Kind::Scout | Kind::Interceptor => 0.04,
            Kind::Carrier | Kind::Dreadnought | Kind::Flagship => 1.0,
            Kind::Cruiser => 0.3,
            _ => 0.08,
        }
    }

    pub fn points(self) -> u32 {
        match self {
            Kind::Scout => 100,
            Kind::Gunship => 400,
            Kind::Interceptor => 250,
            Kind::Mine => 150,
            Kind::Crawler => 200,
            Kind::Lancer => 500,
            Kind::Jammer => 600,
            Kind::Carrier => 3000,
            Kind::Cruiser => 1500,
            Kind::Dreadnought => 5000,
            Kind::Flagship => 8000,
        }
    }

    /// Too big to ram: flying into one hurts, and it shrugs it off.
    pub fn big(self) -> bool {
        matches!(self, Kind::Carrier | Kind::Cruiser | Kind::Dreadnought | Kind::Flagship)
    }

    /// A bomb only takes a heavy blow off it, it doesn't sink it.
    pub fn heavy(self) -> bool {
        matches!(self, Kind::Dreadnought | Kind::Flagship)
    }

    /// Where its turrets sit, in dots from its top-left: the cruiser's two
    /// above and below amidships, the dreadnought's three a side, fired in
    /// this order.
    pub fn turrets(self) -> &'static [(f32, f32)] {
        match self {
            Kind::Cruiser => &[(17.0, 1.0), (17.0, 13.0)],
            Kind::Dreadnought => &[(15.0, 3.0), (15.0, 17.0), (25.0, 3.0), (25.0, 17.0), (49.0, 3.0), (49.0, 17.0)],
            _ => &[],
        }
    }
}

/// How seasoned a ship is. Further from the start the fleets send more
/// veterans (tougher, quicker to fire) and then elites (tougher still, and
/// their gunships fire fans): pressing on without power-ups gets hard.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Default)]
pub enum Rank {
    #[default]
    Line,
    Veteran,
    Elite,
}

impl Rank {
    /// The rank of a new ship in sector `level`: veterans from sector 2,
    /// elites from sector 4, more of both the further you go.
    pub fn roll(level: u32, rng: &mut Rng) -> Rank {
        let veteran = (level.saturating_sub(1) as f32 * 0.1).min(0.5);
        let elite = (level.saturating_sub(3) as f32 * 0.07).min(0.35);
        let r = rng.unit();
        if r < elite {
            Rank::Elite
        } else if r < elite + veteran {
            Rank::Veteran
        } else {
            Rank::Line
        }
    }

    fn step(self) -> f32 {
        self as u8 as f32
    }
}

/// The flagship's attack cycle: a rest, then the attack, in this order.
const FLAG_REST: f32 = 1.4;
const FLAG_WARN: f32 = 1.0;
const FLAG_BEAM: f32 = 0.8;

/// What a ship does this tick, beyond moving.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    None,
    /// one aimed shot
    Fire,
    /// three shots fanned out to the left
    Fan,
    /// launch a scout from the hangar
    Launch,
    /// the flagship's barrage: seven shots in a wide fan
    Barrage,
    /// every turret fires at once, aimed
    Broadside,
    /// one turret fires, aimed (by its index in `Kind::turrets`)
    Gun(u8),
}

/// A lancer's beam: along its row to the left edge. While `live` is false it is
/// the warning line, and harmless.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Beam {
    pub y: f32,
    pub x_end: f32,
    pub live: bool,
}

const SCOUT_SPEED: f32 = 38.0;
const LEAVE_SPEED: f32 = 60.0;
/// A gunship holds its position this long, then leaves.
const GUNSHIP_STAY: f32 = 9.0;
const INTERCEPT_ENTER: f32 = 70.0;
const INTERCEPT_DASH: f32 = 150.0;
/// The interceptor's tell: it lines up and flashes this long before dashing.
const INTERCEPT_AIM: f32 = 0.7;
/// How fast it slides onto the player's row while aiming, dots per second.
const INTERCEPT_TRACK: f32 = 90.0;
const MINE_DRIFT: f32 = 12.0;
/// A crawler's pace along the wall, in dots per second: a little quicker
/// than the tunnel, so it comes at you.
const CRAWL: f32 = 18.0;
/// The lancer's cycle: rest, warning line, beam.
const LANCE_REST: f32 = 1.6;
const LANCE_WARN: f32 = 1.0;
const LANCE_FIRE: f32 = 0.6;
const LANCER_STAY: f32 = 12.0;
const JAMMER_STAY: f32 = 22.0;
const CARRIER_SPEED: f32 = 7.0;
/// A carrier guarding the gates stays this long before it gives up.
const GUARD_STAY: f32 = 45.0;
const CRUISER_STAY: f32 = 18.0;
const DREAD_SPEED: f32 = 11.0;
/// The dreadnought's cycle: a rest, its six turrets rippling one after
/// another, a rest, its prow beam (warned).
const DREAD_REST: f32 = 1.5;
const DREAD_RIPPLE: f32 = 0.16;
const DREAD_WARN: f32 = 1.1;
const DREAD_BEAM: f32 = 0.7;

#[derive(Clone, Debug)]
pub struct Enemy {
    pub kind: Kind,
    pub side: Side,
    pub x: f32,
    pub y: f32,
    pub hp: u8,
    /// what it started with, for the flagship's bar and its rage
    pub max_hp: u8,
    pub rank: Rank,
    /// seconds of white hit flash left
    pub flash: f32,
    /// its shield: a ring of dots round the hull that soaks up shots until
    /// it is shot away (0: none, or gone)
    pub shield: u8,
    pub shield_max: u8,
    /// seconds the shield glows after a hit
    pub shield_flash: f32,
    /// destroyed by the player (gun or bomb), not by the war: such a kill
    /// may leave a power-up behind
    pub by_player: bool,
    base_y: f32,
    phase: f32,
    age: f32,
    hold_x: f32,
    fire_in: f32,
    /// kind-specific: the interceptor's aim/dash, the lancer's cycle
    stage: u8,
    timer: f32,
    launch_in: f32,
    /// the easier levels' calm: time between shots and attacks, times this
    pub calm: f32,
    /// a flagship's parts, each shot off on its own; none for other ships
    pub parts: Vec<Part>,
    /// a crawler on the ceiling (else the floor)
    pub ceiling: bool,
}

/// A part of a flagship that can be shot off: each runs one of its attacks.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PartKind {
    /// the prow lance: the beam
    Lance,
    /// the gun ports: bursts and the barrage
    Guns,
    /// the hangar amidships: launches
    Hangar,
    /// the engines astern: the sweep up and down the tunnel
    Engines,
}

impl PartKind {
    pub const ALL: [PartKind; 4] = [PartKind::Lance, PartKind::Guns, PartKind::Hangar, PartKind::Engines];

    /// Where it sits on the hull, in dots from the flagship's corner:
    /// (x0, y0, x1, y1), after the flagship's art.
    pub fn area(self) -> (f32, f32, f32, f32) {
        match self {
            PartKind::Lance => (0.0, 8.0, 8.0, 16.0),
            PartKind::Guns => (8.0, 6.0, 22.0, 18.0),
            PartKind::Hangar => (22.0, 9.0, 34.0, 15.0),
            PartKind::Engines => (40.0, 6.0, 48.0, 18.0),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Part {
    pub kind: PartKind,
    pub hp: u8,
    pub max_hp: u8,
    pub flash: f32,
}

impl Part {
    pub fn live(&self) -> bool {
        self.hp > 0
    }
}

impl Enemy {
    pub fn scout(side: Side, x: f32, y: f32, phase: f32, rng: &mut Rng) -> Enemy {
        Enemy::new(Kind::Scout, side, x, y, phase, x, rng)
    }

    pub fn gunship(side: Side, x: f32, y: f32, hold_x: f32, rng: &mut Rng) -> Enemy {
        let phase = rng.range(0.0, std::f32::consts::TAU);
        Enemy::new(Kind::Gunship, side, x, y, phase, hold_x, rng)
    }

    /// Any other kind, holding (if it holds) at `hold_x`. A carrier with a
    /// `hold_x` is a gate guard; with 0 it crosses the tunnel.
    pub fn of(kind: Kind, side: Side, x: f32, y: f32, hold_x: f32, rng: &mut Rng) -> Enemy {
        let phase = rng.range(0.0, std::f32::consts::TAU);
        Enemy::new(kind, side, x, y, phase, hold_x, rng)
    }

    fn new(kind: Kind, side: Side, x: f32, y: f32, phase: f32, hold_x: f32, rng: &mut Rng) -> Enemy {
        Enemy {
            kind,
            side,
            x,
            y,
            hp: kind.hp(),
            max_hp: kind.hp(),
            rank: Rank::Line,
            by_player: false,
            flash: 0.0,
            shield: 0,
            shield_max: 0,
            shield_flash: 0.0,
            base_y: y,
            phase,
            age: 0.0,
            hold_x,
            fire_in: first_shot(kind, rng),
            stage: 0,
            timer: 0.0,
            launch_in: 3.0,
            calm: 1.0,
            parts: Vec::new(),
            ceiling: false,
        }
    }

    /// Sets its rank: a veteran takes half again as many hits, an elite
    /// twice as many.
    pub fn ranked(mut self, rank: Rank) -> Enemy {
        self.rank = rank;
        let hp = (self.kind.hp() as f32 * (1.0 + 0.5 * rank.step())).round().min(250.0) as u8;
        self.hp = hp;
        self.max_hp = hp;
        self
    }

    /// Gives it a shield of `n` hits.
    pub fn shielded(mut self, n: u8) -> Enemy {
        self.shield = n;
        self.shield_max = n;
        self
    }

    /// The shield a new ship of this kind and rank carries in sector
    /// `level`: none in sector 1; then the big warships always, elites
    /// always, veterans now and then; a shot or two for a small ship, many
    /// more for a big one, more further on.
    pub fn shield_for(&self, level: u32, rng: &mut Rng) -> u8 {
        if level < 2 || matches!(self.kind, Kind::Mine | Kind::Scout | Kind::Crawler) {
            return 0;
        }
        let chance = match (self.kind, self.rank) {
            (Kind::Cruiser | Kind::Dreadnought | Kind::Carrier, _) => 1.0,
            (_, Rank::Elite) => 1.0,
            (_, Rank::Veteran) => 0.4,
            (Kind::Gunship | Kind::Lancer | Kind::Jammer, Rank::Line) => (level as f32 - 2.0) * 0.08,
            _ => 0.0,
        };
        if rng.unit() >= chance {
            return 0;
        }
        let base = (self.kind.hp() as f32 * 0.5).clamp(2.0, 20.0);
        (base * (1.0 + 0.1 * level.saturating_sub(2) as f32)).round().min(40.0) as u8
    }

    /// Seconds since it came.
    pub fn age(&self) -> f32 {
        self.age
    }

    /// Its shield, as an ellipse round the hull: centre and radii in dots.
    pub fn shield_ring(&self) -> ((f32, f32), (f32, f32)) {
        let (w, h) = self.kind.size();
        let c = (self.x + w / 2.0, self.y + h / 2.0);
        (c, (w / 2.0 + 4.0, h / 2.0 + 4.0))
    }

    /// Whether a point is inside its live shield.
    pub fn in_shield(&self, x: f32, y: f32) -> bool {
        if self.shield == 0 {
            return false;
        }
        let ((cx, cy), (rx, ry)) = self.shield_ring();
        ((x - cx) / rx).powi(2) + ((y - cy) / ry).powi(2) <= 1.0
    }

    /// A flagship for the `n`th boss sector (from 1): each one tougher.
    pub fn flagship(side: Side, x: f32, h: f32, w: f32, n: u32, rng: &mut Rng) -> Enemy {
        let (_, sh) = Kind::Flagship.size();
        let mut e = Enemy::of(Kind::Flagship, side, x, (h - sh) / 2.0, w * 0.66, rng);
        let hp = (Kind::Flagship.hp() as u32 + 30 * n.saturating_sub(1)).min(250) as u8;
        e.hp = hp;
        e.max_hp = hp;
        let part = (hp / 6).max(8);
        e.parts = PartKind::ALL.iter().map(|&kind| Part { kind, hp: part, max_hp: part, flash: 0.0 }).collect();
        e
    }

    /// Its part `kind`, if it has one and it still works.
    pub fn armed(&self, kind: PartKind) -> bool {
        self.parts.is_empty() || self.parts.iter().any(|p| p.kind == kind && p.live())
    }

    /// The live part under `(x, y)`, if any.
    pub fn part_at(&self, x: f32, y: f32) -> Option<usize> {
        self.parts.iter().position(|p| {
            let (x0, y0, x1, y1) = p.kind.area();
            p.live() && x >= self.x + x0 && x < self.x + x1 && y >= self.y + y0 && y < self.y + y1
        })
    }

    /// The middle of part `k`, in dots.
    pub fn part_center(&self, k: usize) -> (f32, f32) {
        let (x0, y0, x1, y1) = self.parts[k].kind.area();
        (self.x + (x0 + x1) / 2.0, self.y + (y0 + y1) / 2.0)
    }

    /// Points for shooting it down: half as many again for a veteran, twice
    /// as many for an elite. (Not more: points bring extra lives, and the
    /// seasoned fleets are meant to be harder, not to pay for themselves.)
    pub fn points(&self) -> u32 {
        self.kind.points() * (2 + self.rank as u32) / 2
    }

    /// Its chance of leaving a power-up: the same whatever its rank.
    pub fn drop_chance(&self) -> f32 {
        self.kind.drop_chance()
    }

    /// The flagship badly hurt, under a third: it attacks faster.
    pub fn raging(&self) -> bool {
        self.kind == Kind::Flagship && (self.hp as u32) * 3 < self.max_hp as u32
    }

    pub fn aabb(&self) -> Aabb {
        let (w, h) = self.kind.size();
        // a little smaller than the sprite, so grazes don't count
        Aabb::new(self.x + 1.0, self.y + 1.0, self.x + w - 1.0, self.y + h - 1.0)
    }

    /// Where shots leave the ship (its nose, on the left).
    pub fn muzzle(&self) -> (f32, f32) {
        (self.x, self.y + self.kind.size().1 / 2.0)
    }

    pub fn gone(&self) -> bool {
        self.x + self.kind.size().0 < -2.0
    }

    /// The interceptor lining up, about to dash: its tell, for the renderer.
    pub fn aiming(&self) -> bool {
        self.kind == Kind::Interceptor && self.stage == 1
    }

    /// Where its `k`th turret is now, in dots.
    pub fn gun(&self, k: usize) -> (f32, f32) {
        let (dx, dy) = self.kind.turrets()[k];
        (self.x + dx, self.y + dy)
    }

    pub fn beam(&self) -> Option<Beam> {
        if self.kind == Kind::Dreadnought {
            if self.stage != 1 || self.timer < DREAD_REST {
                return None;
            }
            let (x, y) = self.muzzle();
            return Some(Beam { y, x_end: x, live: self.timer >= DREAD_REST + DREAD_WARN });
        }
        if self.kind == Kind::Flagship {
            if self.stage != 2 || self.timer < FLAG_REST || !self.armed(PartKind::Lance) {
                return None;
            }
            let (x, y) = self.muzzle();
            return Some(Beam { y, x_end: x, live: self.timer >= FLAG_REST + FLAG_WARN });
        }
        if self.kind != Kind::Lancer || !matches!(self.stage, 1 | 2) {
            return None;
        }
        let (x, y) = self.muzzle();
        Some(Beam { y, x_end: x, live: self.stage == 2 })
    }

    /// Moves; returns what the ship does beyond moving. `target_y` is the row
    /// of the player's ship, which interceptors line up on.
    pub fn update(&mut self, dt: f32, w: f32, h: f32, target_y: f32, rng: &mut Rng) -> Action {
        self.age += dt;
        self.flash = (self.flash - dt).max(0.0);
        self.shield_flash = (self.shield_flash - dt).max(0.0);
        for p in &mut self.parts {
            p.flash = (p.flash - dt).max(0.0);
        }
        let (sw, sh) = self.kind.size();
        let mut action = Action::None;
        match self.kind {
            Kind::Scout => {
                self.x -= SCOUT_SPEED * dt;
                self.y = self.base_y + (self.phase + self.age * 2.2).sin() * 7.0;
            }
            Kind::Gunship => self.hold_then_leave(dt, GUNSHIP_STAY, 0.9, 5.0),
            Kind::Interceptor => match self.stage {
                // in fast, to its line
                0 => {
                    self.x -= INTERCEPT_ENTER * dt;
                    if self.x <= self.hold_x {
                        self.stage = 1;
                    }
                }
                // line up on the player's row: the tell
                1 => {
                    let want = target_y - sh / 2.0;
                    self.y += (want - self.y).clamp(-INTERCEPT_TRACK * dt, INTERCEPT_TRACK * dt);
                    self.timer += dt;
                    if self.timer >= INTERCEPT_AIM {
                        self.stage = 2;
                    }
                }
                _ => self.x -= INTERCEPT_DASH * dt,
            },
            Kind::Mine => {
                self.x -= MINE_DRIFT * dt;
                self.y = self.base_y + (self.phase + self.age * 1.3).sin() * 3.0;
            }
            // the game holds it to the rock (it knows the walls); here it
            // only crawls along
            Kind::Crawler => self.x -= CRAWL * dt,
            Kind::Lancer => {
                self.hold_then_leave(dt, LANCER_STAY, 0.0, 0.0);
                // only cycles while holding, fully on screen
                if self.age < LANCER_STAY && self.x + sw < w {
                    self.timer += dt;
                    let limit = [LANCE_REST, LANCE_WARN, LANCE_FIRE][self.stage as usize];
                    if self.timer >= limit {
                        self.timer = 0.0;
                        self.stage = (self.stage + 1) % 3;
                    }
                } else {
                    self.stage = 0;
                }
            }
            Kind::Jammer => self.hold_then_leave(dt, JAMMER_STAY, 0.6, 4.0),
            Kind::Carrier => {
                if self.hold_x > 0.0 {
                    // a gate guard: glides in front of the gates and stays
                    self.hold_then_leave(dt, GUARD_STAY, 0.4, 6.0);
                } else {
                    self.x -= CARRIER_SPEED * dt;
                    self.y = self.base_y + (self.phase + self.age * 0.4).sin() * 3.0;
                }
                self.launch_in -= dt / self.calm;
                if self.launch_in <= 0.0 && self.x + sw < w {
                    self.launch_in = rng.range(3.5, 5.0);
                    action = Action::Launch;
                }
            }
            Kind::Cruiser => self.hold_then_leave(dt, CRUISER_STAY, 0.35, 10.0),
            Kind::Dreadnought => {
                self.x -= DREAD_SPEED * dt;
                self.y = self.base_y + (self.phase + self.age * 0.3).sin() * 4.0;
                if self.x + sw < w {
                    action = self.dreadnought_attack(dt / self.calm);
                }
            }
            Kind::Flagship => {
                // in to its place, then a slow sweep up and down the tunnel
                self.x += (self.hold_x - self.x) * (1.0 * dt).min(1.0);
                // with its engines shot off it barely moves
                let drive = if self.armed(PartKind::Engines) { 0.8 } else { 0.25 };
                let sweep = ((h - sh) / 2.0 - 2.0).max(0.0) * drive;
                self.y = (h - sh) / 2.0 + (self.age * 0.45).sin() * sweep;
                if self.x + sw < w + 2.0 {
                    action = self.flagship_attack(dt / self.calm);
                }
            }
        }
        self.y = self.y.clamp(0.0, (h - sh).max(0.0));
        if action != Action::None {
            return action;
        }
        self.fire_in -= dt / self.calm;
        // only fire once fully on screen; some kinds never do
        let armed = matches!(self.kind, Kind::Scout | Kind::Gunship | Kind::Carrier | Kind::Cruiser | Kind::Crawler);
        if armed && self.fire_in <= 0.0 && self.x + sw < w {
            // veterans and elites fire sooner
            let quick = 1.0 + 0.3 * self.rank.step();
            self.fire_in = match self.kind {
                Kind::Scout => rng.range(2.5, 5.0),
                Kind::Crawler => rng.range(2.5, 4.5),
                Kind::Carrier => rng.range(2.2, 3.0),
                Kind::Cruiser => rng.range(1.5, 2.2),
                _ => rng.range(1.0, 1.8),
            } / quick;
            if self.kind == Kind::Cruiser {
                // both turrets, then a fan from the prow, turn about
                self.stage ^= 1;
                return if self.stage == 1 { Action::Broadside } else { Action::Fan };
            }
            let fan = self.kind == Kind::Carrier || (self.kind == Kind::Gunship && self.rank == Rank::Elite);
            return if fan { Action::Fan } else { Action::Fire };
        }
        Action::None
    }

    /// The flagship's cycle: rest, then a burst of three aimed shots, a
    /// barrage, a warned beam along its row, or two launches; round again.
    fn flagship_attack(&mut self, dt: f32) -> Action {
        // a stage whose part is shot off is skipped
        let runs = |e: &Enemy, stage: u8| match stage {
            0 | 1 => e.armed(PartKind::Guns),
            2 => e.armed(PartKind::Lance),
            _ => e.armed(PartKind::Hangar),
        };
        if !(0..4).any(|s| runs(self, s)) {
            // every weapon gone: only the hull's own guns, now and then
            let before = self.timer;
            self.timer += dt;
            if self.timer >= FLAG_REST + 1.0 {
                self.timer = 0.0;
            }
            return if before < FLAG_REST && self.timer >= FLAG_REST { Action::Fire } else { Action::None };
        }
        while self.timer == 0.0 && !runs(self, self.stage) {
            self.stage = (self.stage + 1) % 4;
        }
        let before = self.timer;
        self.timer += dt * if self.raging() { 1.5 } else { 1.0 };
        let at = |t: f32| before < FLAG_REST + t && self.timer >= FLAG_REST + t;
        let (action, ends) = match self.stage {
            0 => ([0.0, 0.2, 0.4].into_iter().any(at).then_some(Action::Fire), 0.6),
            1 => (at(0.0).then_some(Action::Barrage), 0.3),
            2 => (None, FLAG_WARN + FLAG_BEAM),
            _ => ([0.0, 0.4].into_iter().any(at).then_some(Action::Launch), 0.6),
        };
        // its part shot off mid-attack: the attack stops there
        let action = action.filter(|_| runs(self, self.stage));
        if self.timer >= FLAG_REST + ends {
            self.timer = 0.0;
            self.stage = (self.stage + 1) % 4;
        }
        action.unwrap_or(Action::None)
    }

    /// The dreadnought's cycle: rest, then its turrets one after another
    /// down the hull; rest, then the warned beam from its prow. Seasoned
    /// crews work it faster.
    fn dreadnought_attack(&mut self, dt: f32) -> Action {
        let before = self.timer;
        self.timer += dt * (1.0 + 0.2 * self.rank.step());
        let at = |t: f32| before < DREAD_REST + t && self.timer >= DREAD_REST + t;
        let guns = Kind::Dreadnought.turrets().len();
        let (action, ends) = match self.stage {
            0 => ((0..guns).find(|&k| at(k as f32 * DREAD_RIPPLE)).map(|k| Action::Gun(k as u8)), guns as f32 * DREAD_RIPPLE),
            _ => (None, DREAD_WARN + DREAD_BEAM),
        };
        if self.timer >= DREAD_REST + ends {
            self.timer = 0.0;
            self.stage = (self.stage + 1) % 2;
        }
        action.unwrap_or(Action::None)
    }

    /// Glides to `hold_x`, bobbing, for `stay` seconds, then leaves left.
    fn hold_then_leave(&mut self, dt: f32, stay: f32, bob_speed: f32, bob: f32) {
        if self.age < stay {
            self.x += (self.hold_x - self.x) * (1.5 * dt).min(1.0);
        } else {
            self.x -= LEAVE_SPEED * dt;
        }
        self.y = self.base_y + (self.phase + self.age * bob_speed).sin() * bob;
    }
}

fn first_shot(kind: Kind, rng: &mut Rng) -> f32 {
    match kind {
        Kind::Scout => rng.range(1.5, 4.0),
        Kind::Crawler => rng.range(1.0, 3.5),
        Kind::Carrier => rng.range(2.0, 3.0),
        Kind::Cruiser => rng.range(1.5, 2.5),
        _ => rng.range(1.2, 2.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(e: &mut Enemy, secs: f32, target_y: f32) -> Vec<Action> {
        let mut rng = Rng::new(4);
        (0..(secs * 60.0) as usize).map(|_| e.update(1.0 / 60.0, 200.0, 80.0, target_y, &mut rng)).filter(|a| *a != Action::None).collect()
    }

    #[test]
    fn an_interceptor_lines_up_on_the_player_then_dashes() {
        let mut e = Enemy::of(Kind::Interceptor, Side::Amber, 200.0, 10.0, 150.0, &mut Rng::new(1));
        run(&mut e, 1.0, 60.0);
        assert!(e.aiming(), "the tell");
        run(&mut e, 0.35, 60.0);
        assert!(e.aiming() && (e.y + 3.0 - 60.0).abs() < 2.0, "on the player's row: {}", e.y);
        let x = e.x;
        run(&mut e, 0.5, 60.0);
        assert!(x - e.x > 60.0, "and dashing");
    }

    #[test]
    fn a_lancer_warns_before_its_beam_and_the_warning_is_harmless() {
        let mut e = Enemy::of(Kind::Lancer, Side::Jade, 150.0, 20.0, 150.0, &mut Rng::new(1));
        run(&mut e, 1.7, 0.0);
        assert_eq!(e.beam().map(|b| b.live), Some(false), "warning first");
        run(&mut e, 1.0, 0.0);
        assert_eq!(e.beam().map(|b| b.live), Some(true), "then the beam");
        assert!(run(&mut e, 5.0, 0.0).is_empty(), "lancers never fire bullets");
    }

    #[test]
    fn a_carrier_launches_and_fires_fans() {
        let mut e = Enemy::of(Kind::Carrier, Side::Amber, 150.0, 20.0, 0.0, &mut Rng::new(1));
        let actions = run(&mut e, 12.0, 0.0);
        assert!(actions.contains(&Action::Launch) && actions.contains(&Action::Fan));
    }

    #[test]
    fn the_flagship_works_through_bursts_barrages_its_beam_and_launches() {
        let mut e = Enemy::flagship(Side::Jade, 150.0, 80.0, 200.0, 1, &mut Rng::new(1));
        let mut beam = (false, false);
        let mut rng = Rng::new(4);
        let mut seen = vec![];
        for _ in 0..60 * 14 {
            let a = e.update(1.0 / 60.0, 200.0, 80.0, 40.0, &mut rng);
            if a != Action::None {
                seen.push(a);
            }
            if let Some(b) = e.beam() {
                if b.live {
                    beam.1 = true;
                } else {
                    beam.0 = true;
                }
            }
        }
        for a in [Action::Fire, Action::Barrage, Action::Launch] {
            assert!(seen.contains(&a), "{a:?} in {seen:?}");
        }
        assert_eq!(beam, (true, true), "the beam is warned before it fires");
        e.hp = e.max_hp / 4;
        assert!(e.raging());
    }

    #[test]
    fn a_flagship_without_its_guns_and_hangar_only_beams() {
        let mut e = Enemy::flagship(Side::Jade, 150.0, 80.0, 200.0, 1, &mut Rng::new(1));
        for p in e.parts.iter_mut().filter(|p| matches!(p.kind, PartKind::Guns | PartKind::Hangar)) {
            p.hp = 0;
        }
        let mut rng = Rng::new(4);
        let (mut seen, mut beam) = (vec![], false);
        for _ in 0..60 * 14 {
            let a = e.update(1.0 / 60.0, 200.0, 80.0, 40.0, &mut rng);
            if a != Action::None {
                seen.push(a);
            }
            beam |= e.beam().is_some_and(|b| b.live);
        }
        assert!(seen.is_empty() && beam, "{seen:?}");
        // and with the lance gone too, only the hull's own guns now and then
        e.parts.iter_mut().for_each(|p| p.hp = 0);
        let seen: Vec<Action> = (0..60 * 10).map(|_| e.update(1.0 / 60.0, 200.0, 80.0, 40.0, &mut rng)).filter(|a| *a != Action::None).collect();
        assert!(!seen.is_empty() && seen.iter().all(|a| *a == Action::Fire) && e.beam().is_none(), "{seen:?}");
    }

    #[test]
    fn a_cruiser_fires_both_turrets_then_a_fan_and_a_dreadnought_ripples_then_beams() {
        let mut c = Enemy::of(Kind::Cruiser, Side::Amber, 200.0, 30.0, 130.0, &mut Rng::new(1));
        let seen = run(&mut c, 8.0, 40.0);
        assert!(seen.contains(&Action::Broadside) && seen.contains(&Action::Fan), "{seen:?}");
        assert!(seen.windows(2).all(|w| w[0] != w[1]), "turn about: {seen:?}");

        let mut d = Enemy::of(Kind::Dreadnought, Side::Jade, 130.0, 30.0, 0.0, &mut Rng::new(1));
        let mut rng = Rng::new(4);
        let (mut guns, mut beam) = (vec![], (false, false));
        for _ in 0..60 * 7 {
            if let Action::Gun(k) = d.update(1.0 / 60.0, 200.0, 80.0, 40.0, &mut rng) {
                guns.push(k);
            }
            if let Some(b) = d.beam() {
                if b.live { beam.1 = true } else { beam.0 = true }
            }
        }
        assert_eq!(&guns[..6], &[0, 1, 2, 3, 4, 5], "down the hull, one after another");
        assert_eq!(beam, (true, true), "the prow beam is warned first");
        assert!(d.x < 130.0, "and it keeps crossing");
        let (gx, gy) = d.gun(5);
        let b = d.aabb();
        assert!(gx > b.x0 && gx < b.x1 && gy > d.y && gy < d.y + 18.0, "its turrets are on its hull");
    }

    #[test]
    fn further_on_the_fleets_send_veterans_then_elites() {
        let mut rng = Rng::new(9);
        let count = |level: u32, rank: Rank, rng: &mut Rng| (0..1000).filter(|_| Rank::roll(level, rng) == rank).count();
        assert_eq!(count(1, Rank::Line, &mut rng), 1000, "sector 1: line ships only");
        assert_eq!(count(3, Rank::Elite, &mut rng), 0, "no elites before sector 4");
        assert!(count(3, Rank::Veteran, &mut rng) > 100);
        assert!(count(6, Rank::Elite, &mut rng) > 120 && count(6, Rank::Line, &mut rng) < 400, "by sector 6 most are seasoned");
        let line = Enemy::of(Kind::Gunship, Side::Amber, 0.0, 0.0, 0.0, &mut rng);
        let elite = Enemy::of(Kind::Gunship, Side::Amber, 0.0, 0.0, 0.0, &mut rng).ranked(Rank::Elite);
        assert_eq!((line.hp, elite.hp), (4, 8));
        assert_eq!((line.points(), elite.points()), (400, 800));
    }

    #[test]
    fn jammers_and_mines_never_fire() {
        for kind in [Kind::Jammer, Kind::Mine] {
            let mut e = Enemy::of(kind, Side::Amber, 150.0, 20.0, 150.0, &mut Rng::new(1));
            assert!(run(&mut e, 10.0, 0.0).is_empty(), "{kind:?}");
        }
    }
}
