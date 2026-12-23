//! The simulation: no terminal in here, so it runs headless in tests.

pub mod chatter;
pub mod cockpit;
pub mod cue;
pub mod echo;
pub mod enemy;
pub mod flow;
pub mod fx;
pub mod intercept;
pub mod home;
pub mod intro;
pub mod level;
pub mod powerup;
pub mod rng;
pub mod route;
pub mod sector;
pub mod ship;
pub mod shot;
pub mod spawn;
pub mod stats;
pub mod stars;
pub mod terrain;
pub mod typing;
pub mod warp;

use crate::input::Controls;
use chatter::Chatter;
use cockpit::Cockpit;
use cue::Cue;
use enemy::{Action, Enemy, Kind, Rank, Side};
use flow::{Flow, Pace};
use fx::{Particle, Tint};
use level::Level;
use powerup::{Drop, Loot, Pod, PodSpawner, PowerUp, Powers, Shelf, SHELF_ID};
use rng::Rng;
use route::Route;
use sector::{Phase, Sector};
use ship::{Hit, Ship};
use shot::{Bolt, Owner, Shot};
use spawn::Spawner;
use stars::Starfield;
use stats::{Chain, Stats};
use terrain::Terrain;
use typing::{Key, Target, Typing};
use warp::Maw;

/// Fixed simulation step: 60 Hz, as in Entity.
pub const DT: f32 = 1.0 / 60.0;
const SHOT_SPEED: f32 = 260.0;
const ENEMY_SHOT_SPEED: f32 = 70.0;
/// Chance that a ship fires at the other side rather than at the player:
/// half the time at first, less the further you go, as word of you spreads.
const WAR_FIRE: f32 = 0.5;
/// Weapon power-ups held (a level counting once) for the full drive, and
/// how fast the drive follows what's held, per second.
const MIGHT_FULL: f32 = 8.0;
const MIGHT_EASE: f32 = 0.35;
/// At the full drive the tunnel runs this much faster, and the war's ships
/// and fire move this much quicker.
const DRIVE_SCROLL: f32 = 0.5;
const DRIVE_ACTION: f32 = 0.35;
/// Each weapon power-up held makes pods come this much more slowly, and a
/// kill this much less likely to leave one.
const POD_SCARCITY: f32 = 0.45;
const DROP_SCARCITY: f32 = 0.7;
/// Sinking a big ship turns the enemy fire in the air to these points a shot,
/// and this much shield a shot, up to a fifth of the bar.
const CANCEL_POINTS: u32 = 10;
/// How fast a crawler follows the rock's face as it changes, per second.
const CLING: f32 = 14.0;
/// A flagship's part shot off: its points, and the share of the hull's
/// hits it takes with it (a tenth).
const PART_POINTS: u32 = 1000;
const PART_TO_HULL: u8 = 10;
/// Capsules thin out too the more the ship carries, and the armory's prices
/// go up one for every this many power-ups held.
const CAPSULE_SCARCITY: f32 = 0.5;
const PRICE_STEP: usize = 3;
const CANCEL_SHIELD: f32 = 0.01;
const CANCEL_SHIELD_MAX: f32 = 0.2;
const WAR_FIRE_LATE: f32 = 0.25;
/// How much a jammer on screen takes off every echo's clarity.
const JAM: f32 = 0.3;
const MINE_SHRAPNEL: usize = 8;
/// Extra lives: at this score, then every so many points more.
const EXTEND_FIRST: u32 = 30_000;
const EXTEND_EVERY: u32 = 60_000;
const MAX_LIVES: u8 = 5;
/// After a letter typed, the war stays slow this long (on the easier
/// levels), the last `FOCUS_EASE` of it easing back to full speed.
const FOCUS_HOLD: f32 = 1.6;
const FOCUS_EASE: f32 = 0.5;
/// The easier levels' shield recharges after this long untouched.
const RECHARGE_AFTER: f32 = 4.0;
/// How far ahead and behind (dots) a ship looks for rock in its way, and
/// how quickly it steps aside (a rate a second).
const ROCK_LOOK: f32 = 16.0;
const ROCK_DODGE: f32 = 4.0;
/// Scraping a tunnel wall: a nag, not a bullet.
const SCRAPE_DAMAGE: f32 = 0.1;
/// Every this many sectors is a boss sector: a fleet's flagship comes, and
/// the gates wait until it falls.
pub const BOSS_EVERY: u32 = 3;
/// When the flagship arrives, in sector time.
const BOSS_AT: f32 = 26.0;
/// What a smart bomb takes off a flagship (it can't be bombed away whole).
const BOMB_ON_FLAGSHIP: u8 = 20;
/// A lancer's beam takes this much shield.
const BEAM_DAMAGE: f32 = 0.5;
/// Seconds the field takes to swing round after a portal.
pub const TURN_TIME: f32 = 1.6;
/// How long a receiver note stays up, in seconds.
const NOTE_TIME: f32 = 6.0;
const MISSILE_SPEED: f32 = 170.0;
/// A lander's missile: slower than yours, turning gently, and it stops
/// turning once past the ship. Your fire can shoot it down.
const ENEMY_MISSILE_SPEED: f32 = 58.0;
const ENEMY_MISSILE_TURN: f32 = 0.22;
const MISSILE_POINTS: u32 = 50;
/// How fast a lander comes down onto the rock, dots a second.
const LANDER_DROP: f32 = 30.0;
/// A puffer's spines, thrown out all round.
const SPINES: usize = 10;
/// A force field or a discharge touching the ship.
const FIELD_DAMAGE: f32 = 0.5;
const SHOCK_DAMAGE: f32 = 0.4;
/// How fast the magnet draws a drop in, dots per second.
const MAGNET_PULL: f32 = 110.0;
/// How fast the war slides away behind you while space folds.
const FOLD_SLIDE: f32 = 260.0;

/// An axis-aligned box in dots.
#[derive(Clone, Copy, Debug)]
pub struct Aabb {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
}

impl Aabb {
    pub fn new(x0: f32, y0: f32, x1: f32, y1: f32) -> Aabb {
        Aabb { x0, y0, x1, y1 }
    }

    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x0 && x <= self.x1 && y >= self.y0 && y <= self.y1
    }

    pub fn overlaps(&self, o: &Aabb) -> bool {
        self.x0 <= o.x1 && o.x0 <= self.x1 && self.y0 <= o.y1 && o.y0 <= self.y1
    }

    pub fn center(&self) -> (f32, f32) {
        ((self.x0 + self.x1) / 2.0, (self.y0 + self.y1) / 2.0)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    /// the opening story crawl
    Intro,
    /// the tutorial: repairing the receiver, the first echo
    Cockpit,
    Flight,
    /// through a portal: the field swings round to the new heading
    Turn,
    /// between sectors: the route map, until Enter
    Map,
    /// out of lives: the war goes on without you
    Over,
    /// arrived
    Home,
    /// the credits roll, after home (or with `--credits`)
    Credits,
}

pub struct Game {
    /// field size in dots
    pub w: f32,
    pub h: f32,
    pub state: State,
    pub ship: Ship,
    pub shots: Vec<Shot>,
    pub enemies: Vec<Enemy>,
    pub particles: Vec<Particle>,
    /// typed letters on their way to the ships whose signals they answer,
    /// and ships sunk by typing, burning and falling
    pub letters: Vec<intercept::Letter>,
    pub wrecks: Vec<intercept::Wreck>,
    next_signal: u32,
    pub stars: Starfield,
    pub score: u32,
    /// the best score ever, as loaded at start; `record` once this run beats it
    pub best: u32,
    pub record: bool,
    pub chain: Chain,
    pub stats: Stats,
    /// the score at which the next extra life comes
    next_extend: u32,
    pub tick: u64,
    pub sector: Sector,
    pub terrain: Terrain,
    pub chatter: Chatter,
    pub typing: Typing,
    pub pods: Vec<Pod>,
    /// power-ups destroyed ships left behind, for the pilot to fly into
    pub drops: Vec<Drop>,
    pub powers: Powers,
    /// capsules held for the armory
    pub capsules: u8,
    /// the armory's shelf: every power-up, bought by typing its word
    pub shelf: Vec<Shelf>,
    /// seconds since the last smart bomb, for its flash
    pub bomb_t: f32,
    /// the power-up just claimed or lost, and seconds left to show it
    pub power_note: Option<(String, f32)>,
    pods_spawner: PodSpawner,
    pub route: Route,
    /// seconds spent in the current state (Turn, Map, Home)
    pub state_t: f32,
    /// which way the field swings at a turn: -1 or 1
    pub turn_dir: f32,
    /// the tutorial scene, while it runs
    pub cockpit: Option<Cockpit>,
    /// after the crawl: the controls card, before the cockpit
    pub intro_card: bool,
    /// the turn under way is the one out of the cockpit
    first_turn: bool,
    /// moments to be heard and felt, drained by the main loop each frame
    pub cues: Vec<Cue>,
    /// a line for the receiver (jump results), and seconds it has left
    pub note: Option<(String, f32)>,
    spawner: Spawner,
    rng: Rng,
    /// the run's seed: its order of songs comes from it
    pub seed: u64,
    /// the song playing now (an index in `songs::SONGS`), for the header
    pub playing: Option<u16>,
    /// the tunnel's pace: cruise, rush or drift
    pub flow: Flow,
    /// rift maws in the tunnel, and when this sector's comes (sector time)
    pub maws: Vec<Maw>,
    maw_at: Option<f32>,
    /// when this sector's flagship comes (sector time), in a boss sector
    boss_at: Option<f32>,
    /// seconds left of a space warp under way
    pub warp: f32,
    /// How much the ship carries, eased (0 to 1): the more it has, the faster
    /// the tunnel runs and the quicker the war moves (`scroll`, `action`).
    pub might: f32,
    /// how the ship moved last tick, dots per second: seasoned ships aim ahead of it
    ship_v: (f32, f32),
    /// how hard the war is; Ace unless chosen
    pub level: Level,
    /// after the controls card: the level card, to choose it on
    pub level_card: bool,
    /// a level was chosen on the card, for the main loop to remember
    pub level_picked: bool,
    /// the arrows' last row on the level card, to step once a press
    card_dy: f32,
    /// seconds left of the war slowing after the last letter typed
    focus: f32,
    /// seconds since the ship was last hit: the easier levels' shield
    /// recharges only after a while untouched
    since_hit: f32,
}

impl Game {
    pub fn new(seed: u64) -> Game {
        let mut rng = Rng::new(seed);
        let sector = Sector::new(1, 0.0, &mut rng);
        let route = Route::new(&mut rng);
        let terrain = Terrain::new(1, &mut rng);
        Game {
            w: 0.0,
            h: 0.0,
            state: State::Flight,
            ship: Ship::new(0.0),
            shots: Vec::new(),
            enemies: Vec::new(),
            particles: Vec::new(),
            letters: Vec::new(),
            wrecks: Vec::new(),
            next_signal: intercept::FIRST_ID,
            stars: Starfield::default(),
            score: 0,
            best: 0,
            record: false,
            chain: Chain::default(),
            stats: Stats::default(),
            next_extend: EXTEND_FIRST,
            tick: 0,
            sector,
            terrain,
            chatter: Chatter::new(),
            typing: Typing::default(),
            pods: Vec::new(),
            drops: Vec::new(),
            powers: Powers::default(),
            capsules: 0,
            shelf: Shelf::all(),
            bomb_t: 10.0,
            power_note: None,
            pods_spawner: PodSpawner::default(),
            route,
            state_t: 0.0,
            turn_dir: 1.0,
            cockpit: None,
            intro_card: false,
            first_turn: false,
            cues: Vec::new(),
            note: None,
            spawner: Spawner::default(),
            rng,
            seed,
            playing: None,
            flow: Flow::new(1),
            maws: Vec::new(),
            maw_at: None,
            boss_at: None,
            warp: 0.0,
            might: 0.0,
            ship_v: (0.0, 0.0),
            level: Level::Ace,
            level_card: false,
            level_picked: false,
            card_dy: 0.0,
            focus: 0.0,
            since_hit: 0.0,
        }
    }

    /// A fresh run in the same field.
    pub fn restart(&mut self) {
        let mut g = Game::new(self.rng.next_u64());
        g.best = self.best.max(self.score);
        g.resize_dots(self.w, self.h);
        g.set_level(self.level);
        *self = g;
        log::info!("restart");
    }

    /// The run is over, one way or the other.
    pub fn finished(&self) -> bool {
        matches!(self.state, State::Over | State::Home | State::Credits)
    }

    /// Enter at home: the first finishes the welcome, the next rolls the credits.
    pub fn home_key(&mut self) {
        if self.state != State::Home {
            return;
        }
        if self.state_t < home::summary_at() {
            self.state_t = home::summary_at();
        } else {
            self.roll_credits();
        }
    }

    /// Earth's fighters, flying out to meet the ship at home.
    pub fn escorts(&self) -> Vec<home::Escort> {
        if self.state != State::Home {
            return Vec::new();
        }
        let (cx, cy, _) = home::earth(self.w, self.h, self.state_t);
        home::escorts(self.state_t, (self.ship.x, self.ship.y), (cx * 2.0, cy * 2.0))
    }

    /// The credits roll: after home, or straight away with `--credits`.
    pub fn roll_credits(&mut self) {
        self.enemies.clear();
        self.shots.clear();
        self.set_state(State::Credits);
    }

    /// Starts straight in the tunnel at sector `n`, skipping the opening.
    pub fn start_at(&mut self, n: u32) {
        let closeness = self.closeness();
        self.sector = Sector::new(n.max(1), closeness, &mut self.rng);
        self.terrain = Terrain::new(self.sector.number, &mut self.rng);
        self.new_sector_extras();
        self.set_state(State::Flight);
    }

    /// Sets how hard the war is, at the start of a run: the lives it brings.
    pub fn set_level(&mut self, level: Level) {
        self.level = level;
        self.ship.lives = level.tuning().lives;
        log::info!("level {}", level.name());
    }

    /// Begins with the opening crawl instead of straight in the tunnel.
    pub fn start_intro(&mut self) {
        self.set_state(State::Intro);
    }

    /// A key during the crawl: the first finishes the text, the next flies.
    pub fn intro_key(&mut self) {
        if self.state != State::Intro {
            return;
        }
        if self.state_t < intro::duration() {
            self.state_t = intro::duration();
        } else if !self.intro_card && !self.level_card {
            // the story told: now how to fly
            self.intro_card = true;
        } else if self.intro_card {
            // then how hard
            self.intro_card = false;
            self.level_card = true;
        } else {
            self.level_card = false;
            self.level_picked = true;
            self.set_level(self.level);
            self.cockpit = Some(Cockpit::new(&mut self.rng));
            self.set_state(State::Cockpit);
        }
    }

    /// A letter during the crawl: on the level card a level's first letter
    /// chooses it and flies; elsewhere any letter is as Enter.
    pub fn intro_letter(&mut self, c: char) {
        if self.state == State::Intro && self.level_card {
            if let Some(l) = Level::by_letter(c) {
                self.level = l;
                self.intro_key();
            }
            return;
        }
        self.intro_key();
    }

    /// Enter in the cockpit: skip the tutorial, straight into the first turn.
    pub fn skip_cockpit(&mut self) {
        if self.state == State::Cockpit {
            self.leave_cockpit();
        }
    }

    fn leave_cockpit(&mut self) {
        self.cockpit = None;
        self.turn_dir = 1.0;
        self.first_turn = true;
        self.set_state(State::Turn);
    }

    /// Fits the field to the play area, in cells. The first fit places the ship.
    pub fn resize(&mut self, cols: u16, rows: u16) {
        self.resize_dots(cols as f32 * 2.0, rows as f32 * 4.0);
    }

    fn resize_dots(&mut self, w: f32, h: f32) {
        if (w, h) == (self.w, self.h) {
            return;
        }
        let first = self.w == 0.0;
        self.w = w;
        self.h = h;
        self.stars = Starfield::new(w, h, &mut self.rng);
        if first {
            self.ship = Ship::new(h);
            self.ship.lives = self.level.tuning().lives;
        }
        self.ship.clamp(w, h);
        log::info!("field {w}x{h} dots");
    }

    pub fn update(&mut self, c: &Controls) {
        self.tick += 1;
        // the crawls, opening and at home, type to the typewriter
        let typed = |state: State, t: f32| match state {
            State::Intro => Some(intro::shown(t).trim_end().len()),
            State::Home => Some(home::shown(t).trim_end().len()),
            _ => None,
        };
        let crawl = typed(self.state, self.state_t);
        self.state_t += DT;
        if crawl.is_some_and(|n| typed(self.state, self.state_t).is_some_and(|m| m > n)) {
            self.cues.push(Cue::Typewriter);
        }
        // home: the ship drifts to its place, leaving room for the escort
        if self.state == State::Home {
            let (x, y) = home::ship_station(self.w, self.h);
            let k = (DT * 1.5).min(1.0);
            self.ship.x += (x - self.ship.x) * k;
            self.ship.y += (y - self.ship.y) * k;
        }
        // through a portal the stars streak past
        // the stars stream past in flight, streak through a turn, and hold
        // still while the ship drifts dead in the cockpit scene
        let flying = self.state == State::Flight;
        // the pace: the tunnel and what drifts with it; a fold races past
        if flying {
            let full = (self.powers.held() as f32 / MIGHT_FULL).min(1.0);
            self.might += (full - self.might) * (MIGHT_EASE * DT).min(1.0);
        }
        let speed = self.pace();
        // how far the tunnel moves this tick: what hangs in it (mines, pods,
        // drops) moves with it
        let world = if flying { terrain::SCROLL * speed * DT } else { 0.0 };
        let streak = match self.state {
            State::Turn => 6.0,
            State::Cockpit => 0.0,
            _ => speed,
        };
        self.stars.update(DT, streak, self.w, self.h, &mut self.rng);
        if self.state == State::Turn && self.state_t >= TURN_TIME {
            // the first turn, out of the cockpit, goes straight into sector 1
            let next = match () {
                _ if std::mem::take(&mut self.first_turn) => State::Flight,
                _ if self.route.distance() == 0 => State::Home,
                _ => State::Map,
            };
            self.set_state(next);
        }
        if let Some(c) = &mut self.cockpit {
            if c.update(DT) {
                self.leave_cockpit();
            }
        }
        // the level card: up and down step through the levels
        if self.state == State::Intro && self.level_card {
            let dy = c.dy.signum();
            if dy != self.card_dy {
                if dy < 0.0 {
                    self.level = self.level.easier();
                } else if dy > 0.0 {
                    self.level = self.level.harder();
                }
                if dy != 0.0 {
                    self.cues.push(Cue::Key);
                }
            }
            self.card_dy = dy;
        }
        self.focus = (self.focus - DT).max(0.0);
        let tuning = self.level.tuning();
        // an empty shield stays empty: the next hit costs a life
        self.since_hit += DT;
        if self.state == State::Flight && self.ship.shield > 0.0 && self.since_hit >= RECHARGE_AFTER {
            self.ship.shield = (self.ship.shield + tuning.recharge * DT).min(1.0);
        }
        self.bomb_t += DT;
        self.powers.tick(DT);
        self.chain.tick(DT);
        if self.state == State::Flight {
            self.stats.seconds += DT;
            self.terrain.h = self.h;
            self.terrain.update(DT * speed);
            self.scrape_walls();
            self.chatter.update(DT, &mut self.rng);
        }
        for note in [&mut self.note, &mut self.power_note] {
            if let Some((_, t)) = note {
                *t -= DT;
                if *t <= 0.0 {
                    *note = None;
                }
            }
        }
        // a dash leaves a trail of afterimages
        if self.ship.dash > 0.0 && self.tick.is_multiple_of(2) {
            let (cx, cy) = self.ship.center();
            fx::burst(&mut self.particles, cx - 4.0, cy, 2, 6.0, Tint::Player, &mut self.rng);
        }
        let interval = if self.powers.rapid { 0.06 } else { 0.11 };
        // the heavier the gun, the hotter it runs: a little for a laser, a
        // little for each step of spread; rapid fire heats it no faster
        let laser = if self.powers.laser { 1.1 } else { 1.0 };
        let heat = ship::HEAT_RATE * interval * tuning.heat * laser * (1.0 + 0.08 * self.powers.spread as f32);
        let was = (self.ship.x, self.ship.y);
        let hot = self.ship.overheated;
        let fired = self.state == State::Flight && self.ship.update(c, DT, self.w, self.h, interval, heat);
        if self.state == State::Flight && hot != self.ship.overheated {
            if hot {
                self.cues.push(Cue::Cooled);
            } else {
                self.cues.push(Cue::Overheat);
                self.power_note = Some(("gun overheated · venting".to_string(), 2.0));
                log::debug!("gun overheated");
            }
        }
        // venting: steam off the gun
        if self.state == State::Flight && self.ship.overheated && self.tick.is_multiple_of(2) {
            let (x, y) = self.ship.nose();
            fx::steam(&mut self.particles, x - 4.0, y - 2.0, &mut self.rng);
        }
        self.ship_v = ((self.ship.x - was.0) / DT, (self.ship.y - was.1) / DT);
        if fired {
            let (x, y) = self.ship.nose();
            let bolt = if self.powers.laser { Bolt::Laser } else { Bolt::Gun };
            self.shots.push(Shot::new(x, y, SHOT_SPEED, 0.0, Owner::Player).with(bolt));
            self.cues.push(Cue::Shot);
            let fan: &[f32] = match self.powers.spread {
                0 => &[],
                1 => &[-45.0, 45.0],
                _ => &[-45.0, 45.0, -95.0, 95.0],
            };
            for &vy in fan {
                self.shots.push(Shot::new(x - 2.0, y, SHOT_SPEED * 0.95, vy, Owner::Player).with(bolt));
            }
        }
        // missiles: a pair from the wings every so often while the gun fires,
        // and one from each drone
        if self.state == State::Flight && self.powers.missiles && c.fire && !self.ship.overheated && self.powers.missile_in <= 0.0 {
            self.powers.missile_in = powerup::MISSILE_EVERY;
            let (x, y) = (self.ship.x + 8.0, self.ship.y);
            for (dy, vy) in [(0.0, -60.0), (ship::SHIP_H, 60.0)] {
                self.shots.push(Shot::new(x, y + dy, 90.0, vy, Owner::Player).with(Bolt::Missile));
            }
            for d in &self.powers.drones {
                self.shots.push(Shot::new(d.x + 4.0, d.y + 2.0, 90.0, 0.0, Owner::Player).with(Bolt::Missile));
            }
        }
        if self.state == State::Flight {
            // the drones fly with the ship's weapons: its laser, a faster gun
            // with rapid fire, and a pair of angled shots with spread
            let station = (self.ship.x, self.ship.y);
            let bolt = if self.powers.laser { Bolt::Laser } else { Bolt::Gun };
            let every = if self.powers.rapid { 0.2 } else { 0.32 };
            let fan: &[f32] = if self.powers.spread > 0 { &[0.0, -35.0, 35.0] } else { &[0.0] };
            for d in &mut self.powers.drones {
                if d.update(DT, station, self.h, every) {
                    for &vy in fan {
                        self.shots.push(Shot::new(d.x + 6.0, d.y + 2.0, SHOT_SPEED, vy, Owner::Player).with(bolt));
                    }
                }
            }
            // a maw's pull drags at the ship
            if self.warp <= 0.0 {
                let at = self.ship.center();
                let (mut vx, mut vy) = (0.0, 0.0);
                for m in &self.maws {
                    let (x, y) = m.pull(at);
                    vx += x;
                    vy += y;
                }
                self.ship.x += vx * DT;
                self.ship.y += vy * DT;
                self.ship.clamp(self.w, self.h);
            }
        }
        // slow time: the war, its fire, echoes and pods all run slow; you don't
        let war_dt = if self.powers.slow > 0.0 { DT * powerup::SLOW_FACTOR } else { DT };
        // on the easier levels the war slows while you type, easing back in
        // after the last letter
        let war_dt = war_dt * self.typing_slow();
        // the ships and their fire move quicker the more the ship carries
        let act_dt = war_dt * self.action();
        // a boss sector: the flagship comes, and while it lives the gates
        // wait and the pace holds steady; its own launches are the war
        if flying && self.sector.phase == Phase::Flight && self.boss_at.is_some_and(|t| self.sector.t >= t) {
            self.boss_at = None;
            let side = if self.rng.unit() < 0.5 { Side::Amber } else { Side::Jade };
            let n = self.sector.number / BOSS_EVERY;
            // from the second flagship on, it comes shielded
            let shield = (20 * n.saturating_sub(1)).min(60) as u8;
            self.enemies.push(Enemy::flagship(side, self.w + 4.0, self.h, self.w, n, &mut self.rng).shielded(shield));
            self.sector.hold = true;
            self.cues.push(Cue::Boss);
            let name = if side == Side::Amber { "Amber" } else { "Jade" };
            self.note = Some((format!("\u{26a0} the {name} flagship · the gates wait until it falls"), NOTE_TIME));
            log::info!("flagship in sector {} ({name}, {} hp)", self.sector.number, self.enemies.last().map_or(0, |e| e.hp));
        }
        let boss = self.flagship().is_some();
        if boss {
            self.flow.settle();
        }
        if flying && self.sector.phase == Phase::Flight && self.warp <= 0.0 {
            // a rush brings the war thicker, a drift thins it
            if !boss {
                self.spawner.walls = self.terrain.style != terrain::Style::Open;
                (self.spawner.gap, self.spawner.back) = (tuning.wave_gap, tuning.sectors_back);
                self.spawner.update(DT * speed, self.w, self.h, self.sector.number, &mut self.rng, &mut self.enemies);
            }
            match self.flow.update(DT, &mut self.rng) {
                Some(Pace::Rush) => {
                    self.cues.push(Cue::Rush);
                    self.power_note = Some(("\u{203a}\u{203a}\u{203a} rush".to_string(), 2.5));
                    log::info!("pace: rush");
                }
                Some(p) => log::info!("pace: {p:?}"),
                None => {}
            }
            // the sector goes by with the pace (a rush brings the gates sooner)
            self.sector.advance(war_dt * (speed - 1.0));
            if self.maw_at.is_some_and(|t| self.sector.t >= t) {
                self.maw_at = None;
                let y = self.rng.range(self.h * 0.3, self.h * 0.7);
                self.maws.push(Maw::new(self.w + warp::CORE * 3.0, y));
                self.cues.push(Cue::Rift);
                self.note = Some(("\u{26a0} a rift maw: its pull folds space".to_string(), NOTE_TIME));
                log::info!("rift maw in sector {}", self.sector.number);
            }
        }
        if flying && self.sector.phase == Phase::Portals {
            self.flow.settle();
        }
        // a fold: the sector races by, and the war slides away behind
        if flying && self.warp > 0.0 {
            self.warp = (self.warp - DT).max(0.0);
            self.sector.advance(warp::WARP_SKIP / warp::WARP_TIME * DT);
            // all but a flagship: it holds its ground
            for e in self.enemies.iter_mut().filter(|e| e.kind != Kind::Flagship) {
                e.x -= FOLD_SLIDE * DT;
            }
            for p in &mut self.pods {
                p.x -= FOLD_SLIDE * DT;
            }
            for d in &mut self.drops {
                d.x -= FOLD_SLIDE * DT;
            }
            for s in self.shots.iter_mut().filter(|s| s.owner != Owner::Player) {
                s.x -= FOLD_SLIDE * DT;
            }
        }
        for m in &mut self.maws {
            m.update(war_dt, self.h, speed.min(2.0));
        }
        if flying && self.warp <= 0.0 {
            let ship = self.ship.aabb();
            if let Some(m) = self.maws.iter_mut().find(|m| !m.done && m.aabb().overlaps(&ship)) {
                m.done = true;
                self.start_warp();
            }
        }
        self.maws.retain(|m| !m.done);
        if self.state == State::Flight {
            let was = self.sector.phase;
            let pod_letters: Vec<char> = self.pods.iter().filter(|p| p.live()).filter_map(Target::next_letter).chain(self.enemies.iter().filter(|e| e.live()).filter_map(Target::next_letter)).collect();
            let verdicts: Vec<_> = self.sector.echoes.iter().map(|e| e.verdict()).collect();
            self.sector.update(war_dt, self.w, self.h, &pod_letters, &mut self.rng);
            for (e, before) in self.sector.echoes.iter().zip(verdicts) {
                match (before, e.verdict()) {
                    (echo::Verdict::Pending, echo::Verdict::Jammed) => self.cues.push(Cue::Jammed),
                    (echo::Verdict::Pending, echo::Verdict::Steady) => self.cues.push(Cue::Steady),
                    _ => {}
                }
            }
            if was == Phase::Flight && self.sector.phase == Phase::Portals {
                self.cues.push(Cue::GatesOpen);
            }
            self.enter_portal();
        }
        let target_y = self.ship.center().1;
        // the ship, for the kinds that watch it (nowhere near, unless flying)
        let watched = if self.state == State::Flight { self.ship.center() } else { (-1000.0, -1000.0) };
        for i in 0..self.enemies.len() {
            let beam = self.enemies[i].beam().map(|b| b.live);
            let (field, shock) = (self.enemies[i].field(), self.enemies[i].shock());
            // its own path, then stepped aside from the rock
            let dodge = self.enemies[i].dodge;
            self.enemies[i].y -= dodge;
            self.enemies[i].ship = watched;
            let action = self.enemies[i].update(act_dt, self.w, self.h, target_y, &mut self.rng);
            // mines and landed landers stay where they are in the tunnel
            if self.enemies[i].kind == Kind::Mine || self.enemies[i].landed() {
                self.enemies[i].x -= world;
            }
            self.keep_off_rock(i, act_dt);
            match (beam, self.enemies[i].beam().map(|b| b.live)) {
                (None, Some(false)) => self.cues.push(Cue::Warning),
                (Some(false), Some(true)) => self.cues.push(Cue::Beam),
                _ => {}
            }
            // one pylon of a pair speaks for both
            if self.enemies[i].ceiling && field != Some(true) && self.enemies[i].field() == Some(true) && self.enemies[i].x < self.w {
                self.cues.push(Cue::Field);
            }
            if shock != Some(true) && self.enemies[i].shock() == Some(true) {
                self.cues.push(Cue::Zap);
            }
            match action {
                Action::None => {}
                Action::Fire => self.enemy_fires(i),
                Action::Fan => self.enemy_fan(i, &[-0.35, 0.0, 0.35]),
                Action::Barrage => self.enemy_fan(i, &[-0.75, -0.5, -0.25, 0.0, 0.25, 0.5, 0.75]),
                Action::Broadside => {
                    for k in 0..self.enemies[i].kind.turrets().len() {
                        let at = self.enemies[i].gun(k);
                        self.enemy_fires_from(i, at);
                    }
                }
                Action::Gun(k) => {
                    let at = self.enemies[i].gun(k as usize);
                    self.enemy_fires_from(i, at);
                }
                Action::Lay => {
                    let e = &self.enemies[i];
                    let (w, h) = e.kind.size();
                    let (x, y, side) = (e.x + w - 4.0, e.y + h - 4.0, e.side);
                    let mine = Enemy::of(Kind::Mine, side, x, y, 0.0, &mut self.rng);
                    self.enemies.push(mine);
                    // never laid into the rock
                    self.keep_off_rock(self.enemies.len() - 1, act_dt);
                    self.cues.push(Cue::Lay);
                }
                Action::Missile => {
                    // up or down off the rock first, then it turns after you
                    let e = &self.enemies[i];
                    let (w, h) = e.kind.size();
                    let (x, y) = (e.x + w / 2.0, if e.ceiling { e.y + h } else { e.y });
                    let vy = if e.ceiling { ENEMY_MISSILE_SPEED } else { -ENEMY_MISSILE_SPEED };
                    let side = e.side;
                    self.shots.push(Shot::new(x, y, -ENEMY_MISSILE_SPEED * 0.3, vy, Owner::Enemy(side)).with(Bolt::Missile));
                    self.cues.push(Cue::Missile);
                }
                Action::Spines => {
                    let e = &self.enemies[i];
                    let (cx, cy) = e.aabb().center();
                    let side = e.side;
                    let v = self.shot_speed(e) * 0.8;
                    let turn = self.rng.unit();
                    for k in 0..SPINES {
                        let a = (k as f32 + turn) / SPINES as f32 * std::f32::consts::TAU;
                        self.shots.push(Shot::new(cx + a.cos() * 8.0, cy + a.sin() * 8.0, a.cos() * v, a.sin() * v, Owner::Enemy(side)));
                    }
                    self.cues.push(Cue::Puff);
                }
                Action::Launch => {
                    let e = &self.enemies[i];
                    let (x, y) = (e.x, e.y + e.kind.size().1 / 2.0 - 3.0);
                    let side = e.side;
                    self.enemies.push(Enemy::scout(side, x, y, 0.0, &mut self.rng));
                }
            }
        }
        // crawlers and pylons cling to the rock, up and over the outcrops;
        // a lander comes down onto it and grips it
        for e in self.enemies.iter_mut().filter(|e| e.kind.clings() || e.kind == Kind::Lander) {
            let (cw, ch) = e.kind.size();
            let (top, bottom) = self.terrain.band(e.x + 1.0, e.x + cw - 1.0);
            let to = if e.ceiling { top } else { self.h - bottom - ch };
            if e.kind == Kind::Lander && !e.landed() {
                e.y += (to - e.y).clamp(-LANDER_DROP * act_dt, LANDER_DROP * act_dt);
                if (to - e.y).abs() < 0.5 {
                    e.land();
                }
            } else if e.kind == Kind::Lander {
                // down: it stays put on its rock
                e.y = to;
            } else {
                e.y += (to - e.y) * (CLING * DT).min(1.0);
            }
        }
        self.swing_flails();
        self.give_signals();
        self.fly_letters();
        self.fall_wrecks(world);
        // a jammer on screen scrambles every echo in range
        let jam = if self.enemies.iter().any(|e| e.kind == Kind::Jammer && e.hp > 0 && e.x < self.w) { JAM } else { 0.0 };
        if jam > 0.0 && !self.sector.echoes.is_empty() && self.sector.echoes.iter().all(|e| e.jam == 0.0) {
            self.cues.push(Cue::Jamming);
        }
        for e in &mut self.sector.echoes {
            e.jam = jam;
        }
        for e in &mut self.enemies {
            e.calm = tuning.fire_gap;
        }
        if self.state == State::Flight && self.sector.phase == Phase::Flight {
            let taken = self.taken_letters();
            // the more the ship carries, the rarer the pods
            let scarce = 1.0 + POD_SCARCITY * self.powers.held() as f32;
            if let Some(mut p) = self.pods_spawner.update(DT / scarce, self.w, self.h, self.sector.number, &taken, &mut self.rng) {
                if tuning.shields > 0.0 && p.kind != PowerUp::Shield && self.rng.unit() < tuning.shields {
                    p.kind = PowerUp::Shield;
                }
                self.pods.push(p);
            }
        }
        for p in &mut self.pods {
            p.update(war_dt, self.h, world);
        }
        self.pods.retain(|p| !p.done);
        // missiles home on the nearest ship (or maw) ahead
        let targets: Vec<(f32, f32)> =
            self.enemies.iter().filter(|e| e.hp > 0 && e.x < self.w).map(|e| e.aabb().center()).chain(self.maws.iter().map(|m| (m.x, m.y))).collect();
        let (sx, sy) = self.ship.center();
        for s in self.shots.iter_mut().filter(|s| s.bolt == Bolt::Missile && s.owner != Owner::Player) {
            // a lander's missile comes after you until it's past you
            if s.x > sx + 4.0 && self.state == State::Flight {
                s.home((sx, sy), ENEMY_MISSILE_SPEED, act_dt * ENEMY_MISSILE_TURN);
            }
        }
        for s in self.shots.iter_mut().filter(|s| s.bolt == Bolt::Missile && s.owner == Owner::Player) {
            if let Some(&t) = targets.iter().min_by(|a, b| dist2(**a, (s.x, s.y)).total_cmp(&dist2(**b, (s.x, s.y)))) {
                s.home(t, MISSILE_SPEED, DT);
            } else {
                s.home((s.x + 100.0, s.y), MISSILE_SPEED, DT);
            }
        }
        shot::update(&mut self.shots, DT, act_dt, self.w, self.h);
        // a live force field stops shots, everyone's, where they cross it
        let fields: Vec<(f32, f32, f32)> = self.fields().into_iter().filter(|f| f.3).map(|f| (f.0, f.1, f.2)).collect();
        for s in self.shots.iter_mut() {
            let dt = if s.owner == Owner::Player { DT } else { act_dt };
            let was = s.x - s.vx * dt;
            if let Some(&(fx_, _, _)) = fields.iter().find(|&&(fx_, y0, y1)| (was - fx_) * (s.x - fx_) <= 0.0 && s.y > y0 && s.y < y1) {
                s.spent = true;
                fx::burst(&mut self.particles, fx_, s.y, 3, 18.0, Tint::Spark, &mut self.rng);
            }
        }
        // rock stops shots, everyone's: they break on it in a puff of grit
        for s in self.shots.iter_mut() {
            let (top, bottom) = self.terrain.depth(s.x);
            if s.y < top || s.y > self.h - bottom {
                s.spent = true;
                fx::burst(&mut self.particles, s.x, s.y.max(top).min(self.h - bottom), 3, 12.0, Tint::Spark, &mut self.rng);
            }
        }
        self.shots.retain(|s| !s.spent);
        self.collide();
        // a mine destroyed, by anyone, bursts into shrapnel
        let bursts: Vec<((f32, f32), Side)> = self.enemies.iter().filter(|e| e.kind == Kind::Mine && e.hp == 0).map(|e| (e.aabb().center(), e.side)).collect();
        for ((x, y), side) in bursts {
            for k in 0..MINE_SHRAPNEL {
                let a = k as f32 / MINE_SHRAPNEL as f32 * std::f32::consts::TAU;
                self.shots.push(Shot::new(x, y, a.cos() * ENEMY_SHOT_SPEED, a.sin() * ENEMY_SHOT_SPEED, Owner::Enemy(side)));
            }
        }
        for e in self.enemies.iter().filter(|e| e.hp == 0 && e.by_player) {
            let (cx, cy) = e.aabb().center();
            // a power-up, or failing that perhaps a shield cell, a little apart
            let scarce = 1.0 + DROP_SCARCITY * self.powers.held() as f32;
            let drop = Drop::roll_for(self.level.tuning().shields, e.drop_chance() / scarce, cx, cy, &mut self.rng).or_else(|| Drop::roll_cell(e.kind.cell_chance(), cx, cy, &mut self.rng));
            if let Some(d) = drop {
                log::debug!("drop {:?} from {:?}", d.kind, e.kind);
                self.drops.push(d);
            }
            // capsules for the armory: what makes fighting pay
            let n = e.kind.capsules() / (1.0 + CAPSULE_SCARCITY * self.powers.held() as f32);
            let n = n.floor() as usize + usize::from(self.rng.unit() < n.fract());
            for k in 0..n {
                let a = k as f32 * 2.4;
                self.drops.push(Drop::capsule(cx - 6.0 + a.cos() * 6.0, cy + a.sin() * 6.0));
            }
            if e.kind == Kind::Dreadnought {
                // a dreadnought leaves a second power-up and a cell
                self.drops.extend(Drop::roll_for(self.level.tuning().shields, 1.0, cx + 12.0, cy - 6.0, &mut self.rng));
                self.drops.extend(Drop::roll_cell(1.0, cx + 12.0, cy + 6.0, &mut self.rng));
            }
            if e.kind == Kind::Carrier {
                // a carrier leaves both
                self.drops.extend(Drop::roll_cell(1.0, cx + 10.0, cy, &mut self.rng));
            }
            if e.kind == Kind::Flagship {
                // a flagship leaves a haul: power-ups and shield
                for k in 0..3 {
                    self.drops.extend(Drop::roll_for(self.level.tuning().shields, 1.0, cx - 8.0 + 8.0 * k as f32, cy - 8.0 + 8.0 * k as f32, &mut self.rng));
                }
                self.drops.extend(Drop::roll_cell(1.0, cx + 12.0, cy - 6.0, &mut self.rng));
                self.drops.extend(Drop::roll_cell(1.0, cx + 12.0, cy + 6.0, &mut self.rng));
            }
        }
        // a flagship's shot-off parts smoulder
        if self.tick.is_multiple_of(4) {
            let embers: Vec<(f32, f32)> = self.enemies.iter().flat_map(|e| (0..e.parts.len()).filter(|&k| !e.parts[k].live()).map(|k| e.part_center(k))).collect();
            for (x, y) in embers {
                fx::burst(&mut self.particles, x, y, 1, 12.0, Tint::Spark, &mut self.rng);
            }
        }
        // a big ship sunk: every enemy shot in the air breaks into sparks,
        // points and a little shield for the one who sank it
        if self.enemies.iter().any(|e| e.hp == 0 && e.by_player && e.kind.big()) {
            self.cancel_fire();
        }
        // the flagship down: the gates open soon after
        if self.sector.hold && self.flagship().is_none() {
            self.sector.release();
            self.note = Some(("the flagship falls · the gates open".to_string(), NOTE_TIME));
            log::info!("flagship down in sector {}", self.sector.number);
        }
        let magnet = self.powers.magnet && flying;
        let at = self.ship.center();
        for d in &mut self.drops {
            d.update(war_dt, self.h, world);
            if magnet && d.ready() && dist2((d.x, d.y), at) < powerup::MAGNET_REACH.powi(2) {
                d.pull(at, MAGNET_PULL, DT);
            }
        }
        if self.state == State::Flight {
            let ship = self.ship.aabb();
            let grabbed: Vec<Loot> = self.drops.iter_mut().filter(|d| !d.done && d.ready() && d.aabb().overlaps(&ship)).map(|d| {
                d.done = true;
                d.kind
            }).collect();
            for kind in grabbed {
                self.collect(kind);
            }
        }
        // the seasoned crews want the power-ups too: a veteran or elite ship
        // that flies over one takes it (shield cells are no use to them).
        // There are more of them further on.
        for d in self.drops.iter_mut().filter(|d| !d.done && matches!(d.kind, Loot::Power(_))) {
            let b = d.aabb();
            if let Some(e) = self.enemies.iter().find(|e| e.hp > 0 && e.rank > Rank::Line && e.kind != Kind::Mine && e.aabb().overlaps(&b)) {
                d.done = true;
                let (cx, cy) = b.center();
                fx::burst(&mut self.particles, cx, cy, 8, 25.0, Tint::Side(e.side), &mut self.rng);
                log::debug!("{:?} {:?} took a {:?}", e.side, e.kind, d.kind);
            }
        }
        self.drops.retain(|d| !d.done);
        for e in self.enemies.iter().filter(|e| e.hp == 0) {
            self.cues.push(match e.kind {
                Kind::Flagship | Kind::Dreadnought => Cue::BossDown,
                Kind::Scout | Kind::Interceptor => Cue::Kill,
                Kind::Mine => Cue::Shrapnel,
                _ => Cue::BigKill,
            });
        }
        self.enemies.retain(|e| e.hp > 0 && !e.gone());
        fx::update(&mut self.particles, DT);
        self.extends();
        if self.tick.is_multiple_of(30) {
            log::trace!("tick {} enemies {} shots {} shield {} lives {}", self.tick, self.enemies.len(), self.shots.len(), self.ship.shield, self.ship.lives);
        }
    }

    /// A typed letter, for the typing layer.
    pub fn type_letter(&mut self, c: char) {
        if let (State::Cockpit, Some(cockpit)) = (self.state, &mut self.cockpit) {
            let log = cockpit.log.len();
            let missed = cockpit.flash;
            cockpit.key(c);
            self.cues.push(match () {
                _ if cockpit.log.len() > log => Cue::Repaired,
                // a miss sets the flash; a hit leaves it as it was
                _ if cockpit.flash > missed => Cue::Miss,
                _ => Cue::Key,
            });
            return;
        }
        if self.state != State::Flight {
            return;
        }
        // only what you can see: a target still entering off the right edge
        // can't be locked by a letter you had no way of reading
        let edge = self.w - 2.0;
        let rise = self.price_rise();
        let mut targets: Vec<&mut dyn Target> = self
            .sector
            .echoes
            .iter_mut()
            .map(|e| e as &mut dyn Target)
            .chain(self.pods.iter_mut().map(|p| p as &mut dyn Target))
            .chain(self.enemies.iter_mut().filter(|e| e.signal.is_some()).map(|e| e as &mut dyn Target))
            .filter(|t| t.x() < edge)
            .collect();
        // the armory's shelf comes last: what's out there has first claim
        // on a letter
        let open = self.state == State::Flight;
        for s in &mut self.shelf {
            s.open = open && self.capsules >= (s.cost() + rise).min(powerup::CAPSULES);
        }
        targets.extend(self.shelf.iter_mut().map(|s| s as &mut dyn Target));
        let key = self.typing.key(c, &mut targets);
        if !matches!(key, Key::Miss | Key::Stray) {
            self.focus = FOCUS_HOLD;
        }
        self.stats.keys += 1;
        if matches!(key, Key::Miss | Key::Stray) {
            self.stats.misses += 1;
        }
        self.cues.push(if matches!(key, Key::Miss | Key::Stray) { Cue::Miss } else { Cue::Key });
        // a letter into a ship's signal flies at it from the ship's nose
        let hit = match key {
            Key::Hit => self.typing.lock.map(|id| (id, false)),
            Key::Done(id) => Some((id, true)),
            _ => None,
        };
        if let Some((id, last)) = hit.filter(|h| h.0 >= intercept::FIRST_ID && h.0 < SHELF_ID) {
            let (x, y) = self.ship.nose();
            self.letters.push(intercept::Letter { c, x, y, id, last });
            if last {
                return;
            }
        }
        let Key::Done(id) = key else { return };
        if let Some(e) = self.sector.echo(id) {
            log::info!("decoded echo {id} truth={} {:?}", e.truth, e.text);
            self.score += 50 * e.text.len() as u32;
            self.stats.echoes += 1;
            self.cues.push(Cue::Decoded);
        } else if let Some(i) = self.pods.iter().position(|p| p.id == id) {
            self.stats.pods += 1;
            self.cues.push(Cue::Claimed);
            let pod = self.pods.remove(i);
            self.claim(pod);
        } else if id >= SHELF_ID {
            self.buy((id - SHELF_ID) as usize);
        }
    }

    /// What the armory adds to every price: more the more the ship carries.
    fn price_rise(&self) -> u8 {
        (self.powers.held() / PRICE_STEP).min(powerup::CAPSULES as usize) as u8
    }

    /// What a power-up on the shelf costs now.
    pub fn price(&self, s: &Shelf) -> u8 {
        (s.cost() + self.price_rise()).min(powerup::CAPSULES)
    }

    /// Every enemy shot in the air turned to points and shield.
    fn cancel_fire(&mut self) {
        let mut n = 0u32;
        for s in self.shots.iter_mut().filter(|s| s.owner != Owner::Player) {
            s.spent = true;
            n += 1;
            fx::burst(&mut self.particles, s.x, s.y, 2, 14.0, Tint::Player, &mut self.rng);
        }
        self.shots.retain(|s| !s.spent);
        if n == 0 {
            return;
        }
        self.score += CANCEL_POINTS * n;
        self.ship.shield = (self.ship.shield + (CANCEL_SHIELD * n as f32).min(CANCEL_SHIELD_MAX)).min(1.0);
        self.cues.push(Cue::Cancel);
        self.power_note = Some((format!("+ {n} shots turned to shield"), 2.5));
        log::info!("cancelled {n} enemy shots");
    }

    /// A power-up bought from the armory with capsules.
    fn buy(&mut self, i: usize) {
        let Some(s) = self.shelf.get_mut(i) else { return };
        let (kind, cost) = (s.kind, s.cost());
        s.progress = 0;
        let cost = (cost + self.price_rise()).min(powerup::CAPSULES);
        self.capsules = self.capsules.saturating_sub(cost);
        log::info!("bought {kind:?} for {cost} capsules, {} left", self.capsules);
        self.powers.take(kind, (self.ship.x, self.ship.y));
        if kind == PowerUp::Shield {
            self.ship.shield = 1.0;
            self.cues.push(Cue::Barrier);
        }
        self.cues.push(Cue::Bought);
        let (cx, cy) = self.ship.center();
        fx::burst(&mut self.particles, cx, cy, 12, 30.0, Tint::Player, &mut self.rng);
        self.power_note = Some((format!("+ {}", kind.name()), 2.5));
    }

    /// The pilot flies into a drop: a power-up, or a cell of shield back, no
    /// typing needed.
    fn collect(&mut self, loot: Loot) {
        log::info!("collected a {loot:?} drop");
        let kind = match loot {
            Loot::Power(kind) => kind,
            Loot::Cell => {
                self.ship.shield = (self.ship.shield + powerup::CELL).min(1.0);
                self.score += 25;
                self.cues.push(Cue::Cell);
                return;
            }
            Loot::Capsule => {
                if self.capsules < powerup::CAPSULES {
                    self.capsules += 1;
                } else {
                    self.score += 100;
                }
                self.cues.push(Cue::Capsule);
                return;
            }
        };
        self.score += 100;
        self.stats.pods += 1;
        self.powers.take(kind, (self.ship.x, self.ship.y));
        if kind == PowerUp::Shield {
            self.ship.shield = 1.0;
            self.cues.push(Cue::Barrier);
        }
        self.cues.push(Cue::Claimed);
        self.power_note = Some((format!("+ {}", kind.name()), 2.5));
    }

    fn claim(&mut self, pod: Pod) {
        log::info!("claimed {:?} with {:?}", pod.kind, pod.word);
        self.score += 25 * pod.word.len() as u32;
        self.powers.take(pod.kind, (self.ship.x, self.ship.y));
        if pod.kind == PowerUp::Shield {
            self.ship.shield = 1.0;
            self.cues.push(Cue::Barrier);
        }
        let (cx, cy) = (pod.x + powerup::POD_W / 2.0, pod.y + powerup::POD_H / 2.0);
        fx::burst(&mut self.particles, cx, cy, 14, 40.0, Tint::Player, &mut self.rng);
        self.power_note = Some((format!("+ {}", pod.kind.name()), 2.5));
    }

    /// Letters the live typing targets want next: a new target starts with
    /// none of them, so one key always names one target.
    fn taken_letters(&self) -> Vec<char> {
        let echoes = self.sector.echoes.iter().filter(|e| e.live()).filter_map(Target::next_letter);
        let pods = self.pods.iter().filter(|p| p.live()).filter_map(Target::next_letter);
        let pods = pods.chain(self.enemies.iter().filter(|e| e.live()).filter_map(Target::next_letter));
        // and none the armory could sell now
        let shelf = self.shelf.iter().filter(|s| self.capsules >= self.price(s)).filter_map(Shelf::next_letter);
        echoes.chain(pods).chain(shelf).collect()
    }

    pub fn drop_lock(&mut self) {
        let mut targets: Vec<&mut dyn Target> = self
            .sector
            .echoes
            .iter_mut()
            .map(|e| e as &mut dyn Target)
            .chain(self.pods.iter_mut().map(|p| p as &mut dyn Target))
            .chain(self.shelf.iter_mut().map(|s| s as &mut dyn Target))
            .collect();
        self.typing.drop_lock(&mut targets);
    }

    /// Tab (or the pad's X / right bumper): a dash, if one is ready, with a
    /// trail of afterimages.
    pub fn dash(&mut self, c: &Controls) {
        if self.state == State::Flight && self.ship.start_dash(c) {
            self.cues.push(Cue::Dash);
            let (cx, cy) = self.ship.center();
            fx::burst(&mut self.particles, cx, cy, 10, 25.0, Tint::Player, &mut self.rng);
            log::debug!("dash");
        }
    }

    /// Enter: a smart bomb, if one is carried. Every ship on screen goes, and
    /// all enemy fire.
    pub fn bomb(&mut self) {
        if self.state != State::Flight || self.powers.bombs == 0 {
            return;
        }
        self.powers.bombs -= 1;
        self.bomb_t = 0.0;
        self.cues.push(Cue::Bomb);
        for e in self.enemies.iter_mut().filter(|e| e.x < self.w && e.hp > 0) {
            // a bomb takes a shield down, but the ship inside lives
            if e.shield > 0 {
                e.shield = 0;
                e.shield_flash = 0.3;
                continue;
            }
            // a flagship or a dreadnought only takes a heavy blow
            if e.kind.heavy() && e.hp > BOMB_ON_FLAGSHIP {
                e.hp -= BOMB_ON_FLAGSHIP;
                e.flash = 0.3;
                continue;
            }
            e.hp = 0;
            e.by_player = true;
            let m = self.chain.link();
            self.score += e.points() * m;
            self.stats.kills += 1;
            wreck(&mut self.particles, e, &mut self.rng);
        }
        for m in self.maws.iter_mut().filter(|m| m.x < self.w) {
            m.done = true;
            self.score += warp::POINTS;
            fx::burst(&mut self.particles, m.x, m.y, 24, 60.0, Tint::Spark, &mut self.rng);
        }
        self.shots.retain(|s| s.owner == Owner::Player);
        log::info!("smart bomb, {} left", self.powers.bombs);
    }

    /// How near home, 0 (where the surge left you) to 1.
    pub fn closeness(&self) -> f32 {
        // detours take you further out than the surge did: still 0, never less,
        // or the true echo would read fainter than the fakes
        (1.0 - self.route.distance() as f32 / route::START_DISTANCE as f32).clamp(0.0, 1.0)
    }

    fn set_state(&mut self, state: State) {
        log::info!("state {:?} -> {state:?}", self.state);
        match state {
            State::Turn => self.cues.push(Cue::Jump),
            State::Home => self.cues.push(Cue::Home),
            State::Over => self.cues.push(Cue::GameOver),
            _ => {}
        }
        if matches!(state, State::Over | State::Home) && self.score > self.best {
            self.best = self.score;
            self.record = true;
        }
        self.state = state;
        self.state_t = 0.0;
    }

    /// The jump: a true portal brings home one step closer, a false one adds a
    /// detour. The field swings round, then the map shows where you are.
    fn enter_portal(&mut self) {
        let ship = self.ship.aabb();
        let Some(p) = self.sector.portals.iter().find(|p| p.open() && p.aabb().overlaps(&ship)) else { return };
        let (truth, blind) = (p.truth, self.sector.named(p).is_none());
        let from = self.route.at.1;
        self.route.jump(truth, &mut self.rng);
        self.stats.sectors += 1;
        if truth {
            self.stats.true_jumps += 1;
        } else {
            self.stats.false_jumps += 1;
        }
        let d = self.route.distance();
        let line = match (truth, blind) {
            (true, _) if d == 0 => "the echoes were true · home".to_string(),
            (true, false) => format!("true echo · closer to home · {d} jumps left"),
            (true, true) => format!("a lucky blind gate · {d} jumps left"),
            (false, false) => format!("the echo was jammed · a detour · {d} jumps left"),
            (false, true) => format!("a blind gate, off course · {d} jumps left"),
        };
        log::info!("jump from sector {} truth={truth} to {} distance={d}", self.sector.number, self.route.here().name);
        self.note = Some((line, NOTE_TIME));
        // the field swings the way the route bends on the map
        self.turn_dir = if self.route.at.1 >= from { 1.0 } else { -1.0 };
        self.enemies.clear();
        self.shots.clear();
        self.pods.clear();
        self.drops.clear();
        self.maws.clear();
        self.letters.clear();
        self.wrecks.clear();
        self.warp = 0.0;
        self.flow.settle();
        self.typing = Typing::default();
        self.set_state(State::Turn);
    }

    /// Leaves the map: the next sector begins.
    pub fn fly_on(&mut self) {
        if self.state != State::Map {
            return;
        }
        let closeness = self.closeness();
        self.sector = Sector::new(self.sector.number + 1, closeness, &mut self.rng);
        self.terrain = Terrain::new(self.sector.number, &mut self.rng);
        self.spawner = Spawner::default();
        self.pods_spawner = PodSpawner::default();
        self.new_sector_extras();
        self.ship.x = 8.0;
        // through the gate the shield recharges, as docking re-arms in Zendocon
        self.ship.shield = 1.0;
        self.note = None;
        self.set_state(State::Flight);
    }

    /// A new sector's pace, and whether a rift maw comes (from sector 2, most
    /// sectors, at a random point before the gates).
    fn new_sector_extras(&mut self) {
        let n = self.sector.number;
        self.flow = Flow::new(n);
        self.maws.clear();
        self.warp = 0.0;
        self.maw_at = (n >= 2 && self.rng.unit() < 0.7).then(|| self.rng.range(14.0, 40.0));
        self.boss_at = n.is_multiple_of(BOSS_EVERY).then_some(BOSS_AT);
    }

    /// How fast the war runs for the typist: the level's slow while a letter
    /// was typed lately, easing back over the last `FOCUS_EASE` seconds.
    pub fn typing_slow(&self) -> f32 {
        let slow = self.level.tuning().typing_war;
        let k = (self.focus / FOCUS_EASE).min(1.0);
        1.0 - (1.0 - slow) * k
    }

    /// The flagship on the field, if one is.
    pub fn flagship(&self) -> Option<&Enemy> {
        self.enemies.iter().find(|e| e.kind == Kind::Flagship && e.hp > 0)
    }

    /// How fast this ship's fire flies: quicker further on, and from
    /// veterans and elites.
    /// How fast the tunnel runs: its pace, faster the more the ship
    /// carries; space folding races past.
    pub fn pace(&self) -> f32 {
        match () {
            _ if self.state != State::Flight => 1.0,
            _ if self.warp > 0.0 => 8.0,
            _ => self.flow.speed * (1.0 + DRIVE_SCROLL * self.might),
        }
    }

    /// How quick the war is: its ships and their fire, quicker the more the
    /// ship carries.
    pub fn action(&self) -> f32 {
        1.0 + DRIVE_ACTION * self.might
    }

    fn shot_speed(&self, e: &Enemy) -> f32 {
        let far = (1.0 + 0.04 * self.sector.number.saturating_sub(1) as f32).min(1.35);
        ENEMY_SHOT_SPEED * far * (1.0 + 0.1 * e.rank as u8 as f32) * self.level.tuning().shot_speed
    }

    /// Swallowed by a maw: space folds and the ship is flung ahead along the
    /// sector, safe while it lasts.
    fn start_warp(&mut self) {
        self.warp = warp::WARP_TIME;
        self.ship.grace = self.ship.grace.max(warp::WARP_TIME + 0.6);
        self.score += 500;
        self.cues.push(Cue::Warp);
        self.note = Some(("space folds · flung ahead along the sector".to_string(), NOTE_TIME));
        let (cx, cy) = self.ship.center();
        fx::burst(&mut self.particles, cx, cy, 30, 70.0, Tint::Spark, &mut self.rng);
        log::info!("warp at {:.1}s in sector {}", self.sector.t, self.sector.number);
    }

    /// Extra lives at score milestones: the first at `EXTEND_FIRST`, then every
    /// `EXTEND_EVERY`, up to `MAX_LIVES`.
    fn extends(&mut self) {
        while self.score >= self.next_extend {
            self.next_extend += EXTEND_EVERY;
            if self.ship.lives < MAX_LIVES {
                self.ship.lives += 1;
                self.cues.push(Cue::ExtraLife);
                self.power_note = Some(("+ extra life".to_string(), 2.5));
                log::info!("extra life at {}", self.score);
            }
        }
    }

    /// Ship `i` fires: at the nearest ship of the other side half the time, if
    /// there is one, otherwise at the player.
    fn enemy_fires(&mut self, i: usize) {
        let at = self.enemies[i].muzzle();
        self.enemy_fires_from(i, at);
    }

    /// One aimed shot from ship `i`, leaving it at `(mx, my)` (its nose, or
    /// one of its turrets).
    fn enemy_fires_from(&mut self, i: usize, (mx, my): (f32, f32)) {
        let e = &self.enemies[i];
        let rival = self
            .enemies
            .iter()
            .filter(|o| o.side == e.side.other() && o.x < self.w)
            .map(|o| o.aabb().center())
            .min_by(|a, b| dist2(*a, (mx, my)).total_cmp(&dist2(*b, (mx, my))));
        let far = (self.sector.number.saturating_sub(1) as f32 / 4.0).min(1.0);
        let war_fire = WAR_FIRE + (WAR_FIRE_LATE - WAR_FIRE) * far;
        // veterans lead the ship a little, elites fully: they aim where it's going
        let lead = 0.5 * e.rank as u8 as f32;
        let target = match rival {
            Some(r) if self.rng.unit() < war_fire => r,
            _ if self.state == State::Flight => {
                let (cx, cy) = self.ship.center();
                let t = ((cx - mx).hypot(cy - my) / self.shot_speed(e)).min(1.5);
                (cx + self.ship_v.0 * t * lead, cy + self.ship_v.1 * t * lead)
            }
            // no player: fire straight ahead
            _ => (mx - 1.0, my),
        };
        let (dx, dy) = (target.0 - mx, target.1 - my);
        let len = (dx * dx + dy * dy).sqrt().max(0.001);
        let side = e.side;
        let v = self.shot_speed(e);
        self.shots.push(Shot::new(mx, my, dx / len * v, dy / len * v, Owner::Enemy(side)));
    }

    /// The ship against the tunnel walls: a scrape costs shield, and the wall
    /// pushes the ship back into the open.
    fn scrape_walls(&mut self) {
        let b = self.ship.aabb();
        let (mut top, mut bottom) = (0.0f32, 0.0f32);
        for x in [b.x0, (b.x0 + b.x1) / 2.0, b.x1] {
            let (t, d) = self.terrain.depth(x);
            top = top.max(t);
            bottom = bottom.max(d);
        }
        let floor = self.h - bottom;
        let into = if b.y0 < top {
            top - b.y0
        } else if b.y1 > floor {
            -(b.y1 - floor)
        } else {
            return;
        };
        // flown into the side of an outcrop: pushed back along the tunnel, if
        // that's the shorter way out (it never throws you to its tip)
        let clear = |x: f32| {
            let (t, d) = self.terrain.depth(x);
            b.y0 >= t && b.y1 <= self.h - d
        };
        let back = (1..=24).map(|k| k as f32).find(|&k| clear(b.x1 - k) && clear(b.x0 - k) && clear((b.x0 + b.x1) / 2.0 - k));
        match back {
            Some(k) if top.max(bottom) > self.terrain.wall() && k < into.abs() && self.ship.x - k >= 0.0 => self.ship.x -= k,
            _ => self.ship.y += into,
        }
        self.ship.clamp(self.w, self.h);
        self.ship_hit(SCRAPE_DAMAGE);
    }

    /// The fleet keeps to the open tunnel: ship `i` steps aside from its
    /// own path to pass the rock, looking ahead along it so it eases round
    /// an outcrop rather than jumping, and is never inside the rock where it
    /// is. Where the passage is narrower than the ship, it keeps to its
    /// middle. Jammers and crawlers go their own way.
    fn keep_off_rock(&mut self, i: usize, dt: f32) {
        let e = &mut self.enemies[i];
        if e.kind.in_rock() || self.terrain.style == terrain::Style::Open {
            e.dodge = 0.0;
            return;
        }
        let (w, h) = e.kind.size();
        let room = |(top, bottom): (f32, f32)| (top + 1.0, self.h - bottom - h - 1.0);
        let fit = |y: f32, (lo, hi): (f32, f32)| if hi < lo { (lo + hi) / 2.0 } else { y.clamp(lo, hi) };
        let own = e.y;
        let ahead = room(self.terrain.band(e.x - ROCK_LOOK, e.x + w + ROCK_LOOK));
        e.dodge += (fit(own, ahead) - own - e.dodge) * (ROCK_DODGE * dt).min(1.0);
        e.y = fit(own + e.dodge, room(self.terrain.band(e.x, e.x + w)));
        e.dodge = e.y - own;
    }

    /// Ships coming into view may carry a signal to type back at them: the
    /// warships and ironclads always, some lighter ships, a few at a time,
    /// never two starting with the same letter as anything else typeable.
    fn give_signals(&mut self) {
        let light = self.enemies.iter().filter(|e| e.live() && !matches!(intercept::carries(e.kind), Some((intercept::Tier::Long, _)))).count();
        let mut light = light;
        for i in 0..self.enemies.len() {
            let e = &self.enemies[i];
            if e.rolled || e.hp == 0 || e.x + e.kind.size().0 > self.w {
                continue;
            }
            self.enemies[i].rolled = true;
            let Some((tier, chance)) = intercept::carries(self.enemies[i].kind) else { continue };
            if tier != intercept::Tier::Long && (light >= intercept::MAX_LIGHT || self.rng.unit() >= chance) {
                continue;
            }
            let taken = self.taken_letters();
            if let Some(sig) = intercept::Signal::pick(self.next_signal, tier, self.sector.number, &taken, &mut self.rng) {
                self.next_signal += 1;
                log::debug!("{:?} carries the signal {:?}", self.enemies[i].kind, sig.text);
                self.enemies[i].signal = Some(sig);
                if tier != intercept::Tier::Long {
                    light += 1;
                }
                if self.enemies[i].kind == Kind::Ironclad {
                    self.cues.push(Cue::Warning);
                    self.note = Some(("\u{26a0} an ironclad: no shot gets through its armor · type its signal to sink it".to_string(), NOTE_TIME));
                }
            }
        }
    }

    /// Typed letters fly at their ships; the last one sinks it.
    fn fly_letters(&mut self) {
        let mut sink = Vec::new();
        let mut letters = std::mem::take(&mut self.letters);
        letters.retain_mut(|l| {
            let Some(e) = self.enemies.iter_mut().find(|e| e.hp > 0 && e.signal.as_ref().is_some_and(|s| s.id == l.id)) else { return false };
            if !l.fly(e.aabb().center(), DT) {
                return true;
            }
            e.flash = 0.06;
            fx::burst(&mut self.particles, l.x, l.y, 5, 30.0, Tint::Signal, &mut self.rng);
            if l.last {
                sink.push(l.id);
            }
            false
        });
        self.letters = letters;
        for id in sink {
            if let Some(i) = self.enemies.iter().position(|e| e.hp > 0 && e.signal.as_ref().is_some_and(|s| s.id == id)) {
                self.sink(i);
            }
        }
    }

    /// Ship `i` sunk by its signal: it burns and falls, and pays half again.
    fn sink(&mut self, i: usize) {
        let e = &mut self.enemies[i];
        e.hp = 0;
        e.by_player = true;
        e.flash = 0.0;
        let points = (e.points() as f32 * intercept::SINK_BONUS) as u32;
        self.score += points * self.chain.link();
        self.stats.kills += 1;
        let (cx, cy) = e.aabb().center();
        fx::burst(&mut self.particles, cx, cy, 20, 45.0, Tint::Side(e.side), &mut self.rng);
        let mut ship = e.clone();
        ship.signal = None;
        self.wrecks.push(intercept::Wreck::new(ship, &mut self.rng));
        self.cues.push(Cue::Sunk);
        log::info!("sunk a {:?} by its signal", e.kind);
    }

    /// Wrecks fall burning and smoking, wrecking what they fall through, and
    /// blow up on the rock.
    fn fall_wrecks(&mut self, world: f32) {
        let mut wrecks = std::mem::take(&mut self.wrecks);
        for w in &mut wrecks {
            let (ww, _) = w.ship.kind.size();
            let (_, bottom) = self.terrain.band(w.ship.x + 2.0, w.ship.x + ww - 2.0);
            w.update(DT, self.h - bottom, world);
            let (cx, cy) = w.center();
            // smoke rising off it, fire licking along it
            if self.tick.is_multiple_of(2) {
                fx::steam(&mut self.particles, cx + self.rng.range(-ww / 3.0, ww / 3.0), cy - 2.0, &mut self.rng);
            }
            fx::burst(&mut self.particles, cx + self.rng.range(-ww / 3.0, ww / 3.0), cy, 1, 20.0, Tint::Fire, &mut self.rng);
            // what it falls through goes down with it
            let b = w.ship.aabb();
            for o in self.enemies.iter_mut().filter(|o| o.hp > 0 && !o.kind.big() && o.aabb().overlaps(&b)) {
                o.hp = 0;
                o.by_player = true;
                self.score += o.points() * self.chain.link();
                self.stats.kills += 1;
                wreck(&mut self.particles, o, &mut self.rng);
            }
            if w.down || w.ship.y > self.h {
                // on the rock: up it goes
                let big = w.ship.kind.big();
                let n = if big { 70 } else { 30 };
                fx::burst(&mut self.particles, cx, cy, n, if big { 90.0 } else { 60.0 }, Tint::Fire, &mut self.rng);
                fx::burst(&mut self.particles, cx, cy, n / 2, 50.0, Tint::Side(w.ship.side), &mut self.rng);
                fx::burst(&mut self.particles, cx, cy, n / 3, 30.0, Tint::Spark, &mut self.rng);
                self.cues.push(Cue::Crash);
            }
        }
        wrecks.retain(|w| !w.down && w.ship.y <= self.h && w.ship.x + w.ship.kind.size().0 > -4.0);
        self.wrecks = wrecks;
    }

    /// The war sends nothing more: for tests that set the scene themselves.
    #[cfg(test)]
    pub fn hush(&mut self) {
        self.spawner.hush();
    }

    /// The pylon pairs' force fields: (x, top, bottom, live), from the
    /// ceiling pylon's foot to the floor pylon's, while both stand.
    pub fn fields(&self) -> Vec<(f32, f32, f32, bool)> {
        let mut out = Vec::new();
        for top in self.enemies.iter().filter(|e| e.kind == Kind::Pylon && e.ceiling && e.hp > 0) {
            let Some(state) = top.field() else { continue };
            let Some(low) = self.enemies.iter().find(|e| e.kind == Kind::Pylon && !e.ceiling && e.hp > 0 && e.link == top.link) else { continue };
            let (w, h) = Kind::Pylon.size();
            out.push((top.x + w / 2.0, top.y + h - 1.0, low.y + 1.0, state));
        }
        out
    }

    /// Where a flail is in its throw between catchers `(from, to)`, by their
    /// boxes: held under (or over) one, or swinging across, bowed toward you.
    fn flail_at(from: &Enemy, to: &Enemy, t: f32) -> (f32, f32) {
        let hold = |e: &Enemy| {
            let (w, h) = e.kind.size();
            if e.ceiling { (e.x + w / 2.0, e.y + h + 4.0) } else { (e.x + w / 2.0, e.y - 4.0) }
        };
        let (a, b) = (hold(from), hold(to));
        let k = t * t * (3.0 - 2.0 * t);
        let bow = (t * std::f32::consts::PI).sin() * enemy::FLAIL_SWING;
        (a.0 + (b.0 - a.0) * k - bow, a.1 + (b.1 - a.1) * k)
    }

    /// The arc a flail has just swung through, newest first: for its trail.
    pub fn flail_path(&self, e: &Enemy) -> Vec<(f32, f32)> {
        let Some((high, t)) = e.throw() else { return Vec::new() };
        let catcher = |ceiling: bool| self.enemies.iter().find(|o| o.kind == Kind::Catcher && o.hp > 0 && o.link == e.link && o.ceiling == ceiling);
        let (Some(top), Some(low)) = (catcher(true), catcher(false)) else { return Vec::new() };
        let (from, to) = if high { (top, low) } else { (low, top) };
        (1..=10).map(|k| t - k as f32 * 0.035).take_while(|&u| u > 0.0).map(|u| Game::flail_at(from, to, u)).collect()
    }

    /// The catchers throw their ball between them; with one of them gone it
    /// flies off loose.
    fn swing_flails(&mut self) {
        let (fw, fh) = Kind::Flail.size();
        for i in 0..self.enemies.len() {
            let Some((high, t)) = self.enemies[i].throw() else { continue };
            let link = self.enemies[i].link;
            let catcher = |ceiling: bool| self.enemies.iter().find(|e| e.kind == Kind::Catcher && e.hp > 0 && e.link == link && e.ceiling == ceiling);
            match (catcher(true), catcher(false)) {
                (Some(top), Some(low)) => {
                    let (from, to) = if high { (top, low) } else { (low, top) };
                    let (cx, cy) = Game::flail_at(from, to, t);
                    let e = &mut self.enemies[i];
                    (e.x, e.y) = (cx - fw / 2.0, cy - fh / 2.0);
                }
                _ => self.enemies[i].let_loose(),
            }
        }
    }

    /// A salvo fanned out ahead of ship `i`, at these angles: a carrier's
    /// three, an elite gunship's, a flagship's barrage of seven.
    fn enemy_fan(&mut self, i: usize, angles: &[f32]) {
        let e = &self.enemies[i];
        let (mx, my) = e.muzzle();
        let side = e.side;
        let v = self.shot_speed(e);
        for &a in angles {
            let (sin, cos) = a.sin_cos();
            self.shots.push(Shot::new(mx, my, -cos * v, sin * v, Owner::Enemy(side)));
        }
    }

    fn collide(&mut self) {
        let flying = self.state == State::Flight;
        let ship_box = self.ship.aabb();
        let mut hits: Vec<f32> = Vec::new();
        // lancer beams: a band two dots either side of the row, to the left edge
        if flying {
            for b in self.enemies.iter().filter(|e| e.hp > 0).filter_map(Enemy::beam).filter(|b| b.live) {
                if Aabb::new(0.0, b.y - 2.0, b.x_end, b.y + 2.0).overlaps(&ship_box) {
                    hits.push(BEAM_DAMAGE);
                }
            }
        }
        if flying {
            // a force field, and a sparker's discharge
            for (x, y0, y1, live) in self.fields() {
                if live && Aabb::new(x - 1.5, y0, x + 1.5, y1).overlaps(&ship_box) {
                    hits.push(FIELD_DAMAGE);
                }
            }
            let (sx, sy) = self.ship.center();
            for e in self.enemies.iter().filter(|e| e.hp > 0 && e.shock() == Some(true)) {
                let (cx, cy) = e.aabb().center();
                if (sx - cx).hypot((sy - cy) * 1.4) < enemy::SPARK_REACH + 4.0 {
                    hits.push(SHOCK_DAMAGE);
                }
            }
        }
        // your fire shoots enemy missiles down
        let missiles: Vec<usize> = (0..self.shots.len()).filter(|&k| self.shots[k].bolt == Bolt::Missile && self.shots[k].owner != Owner::Player).collect();
        for k in missiles {
            let (mx, my) = (self.shots[k].x, self.shots[k].y);
            if let Some(s) = self.shots.iter_mut().find(|s| s.owner == Owner::Player && !s.spent && (s.x - mx).abs() < 4.0 && (s.y - my).abs() < 2.5) {
                s.spent = true;
                self.shots[k].spent = true;
                self.score += MISSILE_POINTS * self.chain.link();
                fx::burst(&mut self.particles, mx, my, 10, 35.0, Tint::Spark, &mut self.rng);
            }
        }
        for s in self.shots.iter_mut().filter(|s| !s.spent) {
            let owner = s.owner;
            // a pod is caught in the crossfire: anyone's shot cracks it, and a
            // shot pod is lost. Keep your own fire off it, and type it out
            // before the war breaks it.
            if let Some(p) = self.pods.iter_mut().find(|p| !p.done && p.aabb().contains(s.x, s.y)) {
                s.spent = true;
                let broken = p.shot();
                if broken {
                    self.cues.push(Cue::PodBroken);
                }
                let n = if broken { 10 } else { 3 };
                fx::burst(&mut self.particles, s.x, s.y, n, 30.0, Tint::Spark, &mut self.rng);
                continue;
            }
            if owner == Owner::Player {
                if let Some(m) = self.maws.iter_mut().find(|m| !m.done && m.aabb().contains(s.x, s.y)) {
                    s.spent = true;
                    if m.hit(s.bolt.damage()) {
                        self.score += warp::POINTS * self.chain.link();
                        self.stats.kills += 1;
                        self.cues.push(Cue::BigKill);
                        fx::burst(&mut self.particles, m.x, m.y, 30, 60.0, Tint::Spark, &mut self.rng);
                        self.drops.extend(Drop::roll_for(self.level.tuning().shields, 0.6, m.x, m.y, &mut self.rng));
                    } else {
                        fx::burst(&mut self.particles, s.x, s.y, 3, 30.0, Tint::Spark, &mut self.rng);
                    }
                    continue;
                }
            }
            let hurts = |e: &Enemy| match owner {
                Owner::Player => true,
                Owner::Enemy(side) => e.side != side,
            };
            // a shield soaks the shot up, whatever it is, until it's shot away
            if let Some(e) = self.enemies.iter_mut().find(|e| e.hp > 0 && hurts(e) && e.in_shield(s.x, s.y)) {
                s.spent = true;
                e.shield = e.shield.saturating_sub(s.bolt.damage());
                e.shield_flash = 0.12;
                if e.shield == 0 {
                    let ((cx, cy), (rx, _)) = e.shield_ring();
                    fx::burst(&mut self.particles, cx, cy, 24, rx * 1.5 + 20.0, Tint::Spark, &mut self.rng);
                    if owner == Owner::Player {
                        self.cues.push(Cue::ShieldBreak);
                    }
                } else {
                    fx::burst(&mut self.particles, s.x, s.y, 2, 20.0, Tint::Spark, &mut self.rng);
                }
                continue;
            }
            if let Some(e) = self.enemies.iter_mut().find(|e| e.hp > 0 && hurts(e) && e.kind.armored() && e.aabb().contains(s.x, s.y)) {
                // armor: the shot glances off in sparks
                s.spent = true;
                e.shield_flash = 0.05;
                fx::burst(&mut self.particles, s.x, s.y, 4, 35.0, Tint::Spark, &mut self.rng);
                if owner == Owner::Player && self.tick.is_multiple_of(6) {
                    self.cues.push(Cue::Glance);
                }
                continue;
            }
            if let Some(e) = self.enemies.iter_mut().find(|e| e.hp > 0 && hurts(e) && e.aabb().contains(s.x, s.y)) {
                // a flagship's part takes the hit for the hull while it lasts
                if let Some(k) = e.part_at(s.x, s.y) {
                    s.spent = true;
                    let p = &mut e.parts[k];
                    p.hp = p.hp.saturating_sub(s.bolt.damage());
                    p.flash = 0.08;
                    if p.hp == 0 {
                        // shot off: a blast, a chunk out of the hull, a capsule
                        let (cx, cy) = e.part_center(k);
                        e.hp = e.hp.saturating_sub(e.max_hp / PART_TO_HULL).max(1);
                        e.flash = 0.15;
                        fx::burst(&mut self.particles, cx, cy, 36, 70.0, Tint::Side(e.side), &mut self.rng);
                        fx::burst(&mut self.particles, cx, cy, 16, 40.0, Tint::Spark, &mut self.rng);
                        self.drops.push(Drop::capsule(cx - 8.0, cy));
                        if owner == Owner::Player {
                            self.score += PART_POINTS * self.chain.link();
                        }
                        self.cues.push(Cue::BigKill);
                        log::info!("flagship lost its {:?}", e.parts[k].kind);
                    } else {
                        fx::burst(&mut self.particles, s.x, s.y, 3, 30.0, Tint::Spark, &mut self.rng);
                    }
                    continue;
                }
                // a laser bolt flies on through what it kills
                s.spent = !(s.bolt == Bolt::Laser && e.hp <= s.bolt.damage());
                e.hp = e.hp.saturating_sub(s.bolt.damage());
                e.flash = 0.08;
                if e.hp == 0 {
                    wreck(&mut self.particles, e, &mut self.rng);
                    if owner == Owner::Player {
                        e.by_player = true;
                        let m = self.chain.link();
                        self.score += e.points() * m;
                        self.stats.kills += 1;
                    }
                } else {
                    fx::burst(&mut self.particles, s.x, s.y, 3, 30.0, Tint::Spark, &mut self.rng);
                }
                continue;
            }
            if flying && owner != Owner::Player && ship_box.contains(s.x, s.y) && self.ship.grace <= 0.0 {
                s.spent = true;
                hits.push(ship::BULLET_DAMAGE);
            }
        }
        if flying {
            // the big ships are too big to ram: their hulls are solid, they
            // hurt, and shove the ship out to the nearer open side
            let mut shove = 0.0f32;
            for e in self.enemies.iter_mut().filter(|e| e.hp > 0 && e.aabb().overlaps(&ship_box)) {
                // the spiked ball: it hurts, and swings on
                if e.kind == Kind::Flail {
                    hits.push(ship::RAM_DAMAGE);
                    continue;
                }
                if e.kind.big() {
                    hits.push(ship::RAM_DAMAGE);
                    let b = e.aabb();
                    let (up, down) = (ship_box.y1 - b.y0 + 1.0, b.y1 - ship_box.y0 + 1.0);
                    let room_up = self.ship.y - up >= 0.0;
                    let room_down = self.ship.y + down <= self.h - ship::SHIP_H;
                    shove = if (up <= down && room_up) || !room_down { -up } else { down };
                    continue;
                }
                // a ram destroys the rammer either way
                e.hp = 0;
                let (cx, cy) = e.aabb().center();
                fx::burst(&mut self.particles, cx, cy, 18, 50.0, Tint::Side(e.side), &mut self.rng);
                hits.push(ship::RAM_DAMAGE);
            }
            if shove != 0.0 {
                self.ship.y = (self.ship.y + shove).clamp(0.0, (self.h - ship::SHIP_H).max(0.0));
            }
        }
        for damage in hits {
            self.ship_hit(damage);
        }
    }

    fn ship_hit(&mut self, damage: f32) {
        let damage = damage * self.level.tuning().damage;
        let (cx, cy) = self.ship.center();
        // the barrier: nothing gets through while it lasts
        if self.powers.barrier > 0.0 {
            if self.tick.is_multiple_of(3) {
                fx::burst(&mut self.particles, cx, cy, 3, 40.0, Tint::Spark, &mut self.rng);
            }
            return;
        }
        let hit = self.ship.hit(damage);
        if hit.is_some() {
            self.since_hit = 0.0;
            self.chain.snap();
        }
        match hit {
            None => {}
            Some(Hit::Shield) => {
                self.cues.push(Cue::ShieldHit);
                fx::burst(&mut self.particles, cx, cy, 6, 35.0, Tint::Spark, &mut self.rng);
                // hits wear on what the ship carries
                if let Some(lost) = self.powers.wear(damage) {
                    self.knock_loose(lost);
                }
            }
            Some(Hit::Life) => {
                self.cues.push(Cue::LifeLost);
                fx::burst(&mut self.particles, cx, cy, 30, 60.0, Tint::Player, &mut self.rng);
                if let Some(lost) = self.powers.lose_one() {
                    self.knock_loose(lost);
                }
                self.powers.wear = 0.0;
                log::info!("life lost, {} left", self.ship.lives);
            }
            Some(Hit::Dead) => {
                fx::burst(&mut self.particles, cx, cy, 50, 70.0, Tint::Player, &mut self.rng);
                self.set_state(State::Over);
                log::info!("game over, score {}", self.score);
            }
        }
    }
}

impl Game {
    /// A power-up knocked off the ship: it tumbles away, to be caught again.
    fn knock_loose(&mut self, kind: PowerUp) {
        let (cx, cy) = self.ship.center();
        self.drops.push(Drop::knocked(kind, cx, cy, &mut self.rng));
        self.cues.push(Cue::PowerLost);
        self.power_note = Some((format!("- {}", kind.name()), 2.5));
        log::info!("knocked loose: {kind:?}");
    }
}

/// A ship blown apart: one burst, or for the big ones a burst at each end
/// and one in the middle, wider.
fn wreck(particles: &mut Vec<fx::Particle>, e: &Enemy, rng: &mut Rng) {
    let (cx, cy) = e.aabb().center();
    if !e.kind.big() {
        fx::burst(particles, cx, cy, 18, 50.0, Tint::Side(e.side), rng);
        return;
    }
    let (w, _) = e.kind.size();
    fx::burst(particles, cx, cy, 40, 80.0, Tint::Side(e.side), rng);
    for dx in [-w / 3.0, w / 3.0] {
        fx::burst(particles, cx + dx, cy, 16, 45.0, Tint::Spark, rng);
    }
}

fn dist2(a: (f32, f32), b: (f32, f32)) -> f32 {
    (a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)
}

#[cfg(test)]
mod tests {
    use super::enemy::Side;
    use super::*;

    /// A game at a steady cruise, so a sector takes its set time.
    fn game() -> Game {
        let mut g = Game::new(7);
        g.resize(80, 20);
        g.flow.settle();
        g
    }

    #[test]
    fn a_rush_brings_the_gates_sooner_and_a_drift_later() {
        let gates_at = |pace: Pace| {
            let mut g = game();
            g.flow.pace = pace;
            for t in 1..60 * 120 {
                g.update(&Controls::default());
                g.ship.grace = 1.0;
                if g.sector.phase == Phase::Portals {
                    return t as f32 / 60.0;
                }
            }
            f32::MAX
        };
        let (rush, cruise, drift) = (gates_at(Pace::Rush), gates_at(Pace::Cruise), gates_at(Pace::Drift));
        assert!(rush < cruise - 10.0 && drift > cruise + 10.0, "{rush} {cruise} {drift}");
    }

    #[test]
    fn a_maw_pulls_the_ship_in_and_folds_space_ahead() {
        let mut g = game();
        let (cx, cy) = g.ship.center();
        g.maws.push(Maw::new(cx + 40.0, cy));
        let t0 = g.sector.t;
        let mut warped = false;
        for _ in 0..60 * 4 {
            g.update(&Controls::default());
            warped |= g.warp > 0.0;
        }
        assert!(warped && g.maws.is_empty(), "an idle ship is pulled in and swallowed");
        assert!(g.sector.t - t0 > warp::WARP_SKIP, "flung ahead along the sector: {}", g.sector.t - t0);
        assert!(g.cues.contains(&Cue::Warp));
        // flying away gets clear of one
        let mut g = game();
        let (cx, cy) = g.ship.center();
        g.maws.push(Maw::new(cx + 50.0, cy));
        for _ in 0..60 * 3 {
            g.update(&Controls { dx: 0.0, dy: 1.0, fire: false });
        }
        assert_eq!(g.warp, 0.0, "flying away gets clear");
    }

    #[test]
    fn hits_knock_power_ups_loose_and_they_can_be_caught_again() {
        let mut g = game();
        g.powers.take(PowerUp::Laser, (0.0, 0.0));
        g.ship_hit(ship::BULLET_DAMAGE);
        g.ship.grace = 0.0;
        assert!(g.powers.laser && g.drops.is_empty(), "one bullet: still held");
        g.ship_hit(ship::BULLET_DAMAGE);
        assert!(!g.powers.laser && g.drops.len() == 1, "the second knocks it loose");
        assert!(g.cues.contains(&Cue::PowerLost));
        assert!(!g.drops[0].ready(), "not straight back into the ship");
        for _ in 0..60 {
            g.update(&Controls::default());
        }
        let d = &g.drops[0];
        g.ship.x = d.x - 6.0;
        g.ship.y = d.y - 2.0;
        g.ship.grace = 1.0;
        for _ in 0..10 {
            g.update(&Controls::default());
        }
        assert!(g.powers.laser, "caught again");
    }

    #[test]
    fn a_laser_bolt_flies_on_through_a_kill_and_missiles_home() {
        let mut g = game();
        g.enemies.push(Enemy::scout(Side::Amber, 60.0, 30.0, 0.0, &mut Rng::new(1)));
        g.enemies.push(Enemy::scout(Side::Amber, 90.0, 30.0, 0.0, &mut Rng::new(1)));
        let (x, y) = g.enemies[0].aabb().center();
        g.shots.push(Shot::new(x - 2.0, y, 260.0, 0.0, Owner::Player).with(Bolt::Laser));
        g.collide();
        assert_eq!(g.enemies[0].hp, 0);
        assert!(!g.shots[0].spent, "on through the kill");
        let mut g = game();
        g.enemies.push(Enemy::of(Kind::Mine, Side::Jade, 120.0, 60.0, 0.0, &mut Rng::new(1)));
        g.shots.push(Shot::new(20.0, 10.0, 90.0, 0.0, Owner::Player).with(Bolt::Missile));
        for _ in 0..30 {
            g.update(&Controls::default());
        }
        assert!(g.shots.iter().any(|s| s.bolt == Bolt::Missile && s.vy > 30.0) || g.enemies.iter().all(|e| e.hp < 2), "it turned down toward the mine");
    }

    #[test]
    fn the_ship_stays_in_the_field_and_fires() {
        let mut g = game();
        let c = Controls { dx: 1.0, dy: -1.0, fire: true };
        for _ in 0..30 {
            g.update(&c);
        }
        assert!(g.shots.iter().any(|s| s.owner == Owner::Player), "held fire shoots");
        for _ in 0..600 {
            g.update(&c);
        }
        assert!(g.ship.x + ship::SHIP_W <= g.w && g.ship.y >= 0.0);
    }

    #[test]
    fn player_fire_kills_and_scores() {
        let mut g = game();
        g.enemies.push(Enemy::scout(Side::Amber, 60.0, 30.0, 0.0, &mut Rng::new(1)));
        let e = g.enemies[0].aabb().center();
        g.shots.push(Shot::new(e.0, e.1, 0.0, 0.0, Owner::Player));
        g.collide();
        assert_eq!(g.enemies[0].hp, 0);
        assert_eq!(g.score, 100);
    }

    #[test]
    fn a_side_never_hurts_its_own_ships_but_hurts_the_other() {
        let mut g = game();
        g.enemies.push(Enemy::scout(Side::Amber, 60.0, 30.0, 0.0, &mut Rng::new(1)));
        g.enemies.push(Enemy::scout(Side::Jade, 100.0, 30.0, 0.0, &mut Rng::new(1)));
        let (a, j) = (g.enemies[0].aabb().center(), g.enemies[1].aabb().center());
        g.shots.push(Shot::new(a.0, a.1, 0.0, 0.0, Owner::Enemy(Side::Amber)));
        g.shots.push(Shot::new(j.0, j.1, 0.0, 0.0, Owner::Enemy(Side::Amber)));
        g.collide();
        assert_eq!(g.enemies[0].hp, 1, "Amber fire passes through Amber");
        assert_eq!(g.enemies[1].hp, 0, "and kills Jade");
        assert_eq!(g.score, 0, "war kills don't score");
    }

    #[test]
    fn enemy_fire_drains_the_shield_and_then_lives() {
        let mut g = game();
        let hit = |g: &mut Game| {
            let (x, y) = g.ship.center();
            g.ship.grace = 0.0;
            g.shots.push(Shot::new(x, y, 0.0, 0.0, Owner::Enemy(Side::Jade)));
            g.collide();
        };
        for _ in 0..4 {
            hit(&mut g);
        }
        assert_eq!(g.ship.shield, 0.0);
        hit(&mut g);
        assert_eq!(g.ship.lives, 2);
        for _ in 0..10 {
            hit(&mut g);
        }
        assert_eq!(g.state, State::Over);
    }

    #[test]
    fn a_long_seeded_run_stays_bounded() {
        let mut g = game();
        // three minutes of flying in circles and firing
        for t in 0..60 * 180 {
            let dy = if (t / 90) % 2 == 0 { 1.0 } else { -1.0 };
            g.update(&Controls { dx: 0.0, dy, fire: true });
        }
        assert!(g.enemies.len() <= 20 && g.shots.len() < 400 && g.particles.len() < 2000);
        assert!(g.score > 0, "something got shot down");
    }

    #[test]
    fn a_portal_turns_the_field_then_shows_the_map_then_flies_on() {
        let mut g = game();
        for _ in 0..60 * 62 {
            g.update(&Controls::default());
            g.ship.grace = 1.0;
        }
        assert_eq!(g.sector.phase, Phase::Portals);
        let p = g.sector.portals[0].clone();
        g.ship.x = p.x;
        g.ship.y = p.y + 4.0;
        g.update(&Controls::default());
        assert_eq!(g.state, State::Turn);
        assert!(g.enemies.is_empty(), "the war stays behind");
        for _ in 0..(TURN_TIME * 60.0) as usize + 2 {
            g.update(&Controls::default());
        }
        assert_eq!(g.state, State::Map);
        g.fly_on();
        assert_eq!((g.state, g.sector.number), (State::Flight, 2));
    }

    #[test]
    fn the_last_true_jump_arrives_home() {
        let mut g = game();
        g.route.at = (1, 0);
        for _ in 0..60 * 62 {
            g.update(&Controls::default());
            g.ship.grace = 1.0;
        }
        g.sector.portals[0].truth = true;
        let p = g.sector.portals[0].clone();
        g.ship.x = p.x;
        g.ship.y = p.y + 4.0;
        for _ in 0..(TURN_TIME * 60.0) as usize + 4 {
            g.update(&Controls::default());
        }
        assert_eq!(g.state, State::Home);
    }

    #[test]
    fn the_cockpit_leads_through_the_first_turn_into_sector_one() {
        let mut g = game();
        g.start_intro();
        g.intro_key();
        g.intro_key();
        assert!(g.intro_card, "the controls card after the story");
        g.intro_key();
        assert!(g.level_card, "then the level card");
        g.intro_letter('c');
        assert_eq!((g.state, g.level, g.ship.lives), (State::Cockpit, Level::Cadet, 5), "a level's letter chooses it and flies");
        for c in "reboottunescantheeaglehaslanded".chars() {
            g.type_letter(c);
        }
        for _ in 0..60 * 2 {
            g.update(&Controls::default());
        }
        assert_eq!(g.state, State::Turn);
        for _ in 0..(TURN_TIME * 60.0) as usize + 2 {
            g.update(&Controls::default());
        }
        assert_eq!((g.state, g.sector.number), (State::Flight, 1), "no map before the first sector");
    }

    #[test]
    fn typing_a_pod_word_claims_its_power_and_shooting_it_loses_it() {
        let mut g = game();
        g.pods.push(Pod::new(10_001, PowerUp::Rapid, "flask", 100.0, 20.0));
        for c in "flask".chars() {
            g.type_letter(c);
        }
        assert!(g.powers.rapid && g.pods.is_empty());
        g.pods.push(Pod::new(10_002, PowerUp::Bomb, "glad", 100.0, 20.0));
        for k in 0..powerup::POD_HP {
            assert!(!g.pods[0].done, "it survives {k} hits");
            g.shots.push(Shot::new(102.0, 22.0, 0.0, 0.0, Owner::Player));
            g.collide();
        }
        assert!(g.pods[0].done, "a shot pod is lost in the end");
    }

    #[test]
    fn a_smart_bomb_clears_the_screen() {
        let mut g = game();
        g.powers.bombs = 1;
        g.enemies.push(Enemy::gunship(Side::Jade, 100.0, 20.0, 100.0, &mut Rng::new(1)));
        g.shots.push(Shot::new(50.0, 20.0, -70.0, 0.0, Owner::Enemy(Side::Jade)));
        g.bomb();
        assert!(g.enemies.iter().all(|e| e.hp == 0) && g.shots.is_empty());
        assert_eq!((g.powers.bombs, g.score), (0, 400));
        g.bomb();
        assert_eq!(g.score, 400, "no bombs, no bomb");
    }

    #[test]
    fn a_destroyed_mine_bursts_into_shrapnel() {
        let mut g = game();
        g.enemies.push(Enemy::of(Kind::Mine, Side::Amber, 100.0, 30.0, 0.0, &mut Rng::new(1)));
        g.enemies[0].hp = 1;
        // one tick so it has settled into its bob, then a shot at its heart
        g.enemies[0].update(DT, g.w, g.h, 0.0, &mut Rng::new(1));
        let c = g.enemies[0].aabb().center();
        g.shots.push(Shot::new(c.0, c.1, 0.0, 0.0, Owner::Player));
        g.update(&Controls::default());
        assert_eq!(g.shots.iter().filter(|s| s.owner == Owner::Enemy(Side::Amber)).count(), MINE_SHRAPNEL);
    }

    #[test]
    fn a_live_beam_hurts_and_a_warning_does_not() {
        let mut g = game();
        // a lancer on the ship's row
        let row = g.ship.center().1 - 4.0;
        g.enemies.push(Enemy::of(Kind::Lancer, Side::Jade, 120.0, row, 120.0, &mut Rng::new(1)));
        let mut warned = false;
        for _ in 0..60 * 3 {
            g.update(&Controls::default());
            if g.enemies[0].beam().is_some_and(|b| !b.live) {
                warned = true;
                assert_eq!(g.ship.shield, 1.0, "the warning line is harmless");
            }
        }
        assert!(warned && g.ship.shield < 1.0, "then the beam hits");
    }

    #[test]
    fn a_jammer_scrambles_echoes_until_it_is_shot_down() {
        let mut g = game();
        for _ in 0..60 * 11 {
            g.update(&Controls::default());
            g.ship.grace = 1.0;
        }
        g.enemies.push(Enemy::of(Kind::Jammer, Side::Amber, 120.0, 2.0, 120.0, &mut Rng::new(1)));
        g.update(&Controls::default());
        assert!(!g.sector.echoes.is_empty() && g.sector.echoes.iter().all(|e| e.jam > 0.0));
        let jammer = g.enemies.iter().position(|e| e.kind == Kind::Jammer).unwrap();
        g.enemies[jammer].hp = 0;
        g.update(&Controls::default());
        g.update(&Controls::default());
        assert!(g.sector.echoes.iter().all(|e| e.jam == 0.0));
    }

    #[test]
    fn kills_chain_into_a_multiplier_and_a_hit_breaks_it() {
        let mut g = game();
        for i in 0..6 {
            g.enemies.push(Enemy::scout(Side::Amber, 60.0 + i as f32 * 12.0, 30.0, 0.0, &mut Rng::new(1)));
        }
        let centres: Vec<_> = g.enemies.iter().map(|e| e.aabb().center()).collect();
        for (x, y) in centres {
            g.shots.push(Shot::new(x, y, 0.0, 0.0, Owner::Player));
        }
        g.collide();
        assert_eq!(g.score, 4 * 100 + 2 * 200, "from the fifth kill on, double");
        assert_eq!(g.stats.kills, 6);
        g.ship.grace = 0.0;
        g.ship_hit(ship::BULLET_DAMAGE);
        assert_eq!(g.chain.count, 0);
        assert_eq!(g.chain.best, 6);
    }

    #[test]
    fn a_new_best_is_recorded_at_the_end() {
        let mut g = game();
        g.best = 100;
        g.score = 250;
        g.set_state(State::Over);
        assert!(g.record && g.best == 250 && g.finished());
    }

    /// A bot that knows the answers: it types every echo it can, steers into
    /// the true gate, flies on from each map, and is never hit. The whole
    /// journey must run, crawl to home, without a hitch.
    #[test]
    fn a_bot_can_fly_the_whole_way_home() {
        let mut g = game();
        g.start_intro();
        g.intro_key();
        g.intro_key();
        g.intro_key();
        g.intro_key();
        g.skip_cockpit();
        for _ in 0..60 * 60 * 20 {
            g.ship.grace = 1.0;
            match g.state {
                State::Map => g.fly_on(),
                State::Home => break,
                State::Flight => {
                    // type the next letter of the nearest drifting echo that's on screen
                    let next = g.sector.echoes.iter().filter(|e| e.live() && e.x < g.w - 10.0).min_by(|a, b| a.x.total_cmp(&b.x)).and_then(Target::next_letter);
                    if let Some(c) = next {
                        g.type_letter(c);
                    }
                    if let Some(p) = g.sector.portals.iter().find(|p| p.truth) {
                        g.ship.x = p.x;
                        g.ship.y = p.y + 4.0;
                    }
                }
                _ => {}
            }
            g.update(&Controls { dx: 0.0, dy: 0.0, fire: true });
        }
        assert_eq!(g.state, State::Home, "stuck in {:?} at sector {}", g.state, g.sector.number);
        assert_eq!(g.stats.true_jumps as usize, route::START_DISTANCE);
        assert!(g.stats.echoes > 0 && g.stats.kills > 0 && g.score > 0);
    }

    /// Not a check: a difficulty probe. A naive pilot weaves and fires and
    /// never dodges; how long does it last per sector? Run with
    /// `cargo test probe -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn probe_survival_per_sector() {
        const SEEDS: u64 = 120;
        for level in [1, 2, 3, 5] {
            let mut total = 0.0;
            for seed in 0..SEEDS {
                let mut g = Game::new(seed);
                g.resize(96, 22);
                g.sector = Sector::new(level, 0.0, &mut Rng::new(seed));
                g.terrain = Terrain::new(level, &mut Rng::new(seed));
                let mut t = 0;
                let mut dy = 1.0;
                while g.state == State::Flight && t < 60 * 60 * 5 {
                    // weave, turning back before the walls, as a player would
                    let b = g.ship.aabb();
                    // the walls where it is, and any outcrop coming up
                    let (top, bottom) = (0..10).map(|k| g.terrain.depth(b.x0 + k as f32 * 4.0)).fold((0.0f32, 0.0f32), |a, d| (a.0.max(d.0), a.1.max(d.1)));
                    if (t % 70 == 0) || b.y0 < top + 3.0 || b.y1 > g.h - bottom - 3.0 {
                        dy = if b.y0 < top + 3.0 { 1.0 } else if b.y1 > g.h - bottom - 3.0 { -1.0 } else { -dy };
                    }
                    g.update(&Controls { dx: 0.0, dy, fire: g.ship.heat < 0.85 });
                    // the sector never ends: keep the war coming
                    if g.sector.phase == Phase::Portals {
                        g.sector = Sector::new(level, 0.0, &mut Rng::new(t as u64));
                    }
                    t += 1;
                }
                total += t as f32 / 60.0;
            }
            println!("sector {level}: a naive pilot lasts {:.0} s on average", total / SEEDS as f32);
        }
    }

    /// Not a check: the levels measured. One person alone flies for 5 s,
    /// then types for 4 s with their hands off the arrows (still firing,
    /// the ship drifting as it was), round and round. Reports how long they
    /// last in each sector at each level.
    /// `cargo test --release level_probe -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn level_probe_a_solo_typist() {
        const SEEDS: u64 = 60;
        for level in level::LEVELS {
            let mut line = format!("{:<6}", level.name());
            for number in [1, 2, 3, 5] {
                let mut total = 0.0;
                for seed in 0..SEEDS {
                    let mut g = Game::new(seed);
                    g.resize(96, 22);
                    g.set_level(level);
                    g.sector = Sector::new(number, 0.0, &mut Rng::new(seed));
                    g.terrain = Terrain::new(number, &mut Rng::new(seed));
                    let (mut t, mut dy) = (0, 1.0);
                    while g.state == State::Flight && t < 60 * 60 * 5 {
                        let typing = t % (60 * 9) >= 60 * 5;
                        let b = g.ship.aabb();
                        let (top, bottom) = (0..10).map(|k| g.terrain.depth(b.x0 + k as f32 * 4.0)).fold((0.0f32, 0.0f32), |a, d| (a.0.max(d.0), a.1.max(d.1)));
                        if (t % 70 == 0) || b.y0 < top + 3.0 || b.y1 > g.h - bottom - 3.0 {
                            dy = if b.y0 < top + 3.0 { 1.0 } else if b.y1 > g.h - bottom - 3.0 { -1.0 } else { -dy };
                        }
                        if typing {
                            // a letter every quarter second
                            g.focus = g.focus.max(if t % 15 == 0 { FOCUS_HOLD } else { 0.0 });
                        }
                        g.update(&Controls { dx: 0.0, dy: if typing { 0.0 } else { dy }, fire: g.ship.heat < 0.85 });
                        if g.sector.phase == Phase::Portals {
                            g.sector = Sector::new(number, 0.0, &mut Rng::new(t as u64));
                        }
                        t += 1;
                    }
                    total += t as f32 / 60.0;
                }
                line += &format!("  sector {number}: {:>3.0} s", total / SEEDS as f32);
            }
            println!("{line}");
        }
    }

    #[test]
    fn every_third_sector_a_flagship_comes_and_the_gates_wait_for_it() {
        for (number, boss) in [(2, false), (3, true)] {
            let mut g = game();
            g.start_at(number);
            g.flow.settle();
            for _ in 0..60 * 70 {
                g.update(&Controls::default());
                g.ship.grace = 1.0;
                g.ship.shield = 1.0;
            }
            assert_eq!(g.flagship().is_some(), boss, "sector {number}");
            assert_eq!(g.sector.phase == Phase::Portals, !boss, "sector {number}: the gates wait for the flagship");
            if boss {
                assert!(g.cues.contains(&Cue::Boss) || g.stats.seconds > 0.0);
                g.enemies.iter_mut().filter(|e| e.kind == Kind::Flagship).for_each(|e| {
                    e.hp = 0;
                    e.by_player = true;
                });
                for _ in 0..60 * 5 {
                    g.update(&Controls::default());
                    g.ship.grace = 1.0;
                }
                assert_eq!(g.sector.phase, Phase::Portals, "it falls, and the gates open");
                assert!(g.drops.len() >= 3 || g.powers.held() > 0, "and it leaves a haul");
            }
        }
    }

    #[test]
    fn extra_lives_come_at_milestones_up_to_five() {
        let mut g = game();
        g.score = EXTEND_FIRST;
        g.update(&Controls::default());
        assert_eq!(g.ship.lives, 4);
        g.score = EXTEND_FIRST + 3 * EXTEND_EVERY;
        g.update(&Controls::default());
        assert_eq!(g.ship.lives, MAX_LIVES);
        assert_eq!(g.next_extend, EXTEND_FIRST + 4 * EXTEND_EVERY, "milestones pass even at the cap");
    }

    #[test]
    fn the_shield_recharges_through_the_gate() {
        let mut g = game();
        g.ship.shield = 0.25;
        g.state = State::Map;
        g.fly_on();
        assert_eq!(g.ship.shield, 1.0);
    }

    #[test]
    fn scraping_a_wall_hurts_and_pushes_the_ship_back() {
        let mut g = game();
        g.terrain = Terrain::new(2, &mut Rng::new(3));
        // find a column where the ceiling reaches down
        g.terrain.scroll = (0..2000).map(|s| s as f32).find(|&s| {
            g.terrain.scroll = s;
            g.terrain.depth(g.ship.aabb().x0).0 > 4.0
        }).unwrap();
        g.ship.y = 0.0;
        g.scrape_walls();
        assert!(g.ship.shield < 1.0);
        assert!(g.ship.aabb().y0 >= g.terrain.depth(g.ship.aabb().x0).0 - 0.01);
    }

    #[test]
    fn far_out_on_a_detour_the_true_echo_is_still_the_clearest() {
        let mut g = game();
        g.route.at = (route::MAX_DISTANCE, 0);
        assert_eq!(g.closeness(), 0.0);
        let mut rng = Rng::new(5);
        let mut s = Sector::new(4, g.closeness(), &mut rng);
        for _ in 0..60 * 40 {
            s.update(DT, 160.0, 72.0, &[], &mut rng);
        }
        let truth = s.echoes.iter().find(|e| e.truth).unwrap().clarity;
        assert!(s.echoes.iter().filter(|e| !e.truth).all(|e| e.clarity < truth));
    }

    #[test]
    fn a_target_still_off_screen_cannot_be_locked() {
        let mut g = game();
        g.pods.push(Pod::new(10_001, PowerUp::Rapid, "flask", g.w + 2.0, 20.0));
        g.type_letter('f');
        assert_eq!(g.typing.lock, None);
        g.pods[0].x = g.w - 20.0;
        g.type_letter('f');
        assert_eq!(g.typing.lock, Some(10_001));
    }

    #[test]
    fn a_new_echo_never_shares_a_first_letter_with_a_live_pod() {
        for seed in 0..20 {
            let mut g = Game::new(seed);
            g.resize(80, 20);
            // pods wanting every letter but a handful
            for (i, c) in "abcdefghijklmnopqrstuvw".chars().enumerate() {
                let word: &'static str = Box::leak(c.to_string().into_boxed_str());
                g.pods.push(Pod::new(20_000 + i as u32, PowerUp::Shield, word, 300.0, 10.0));
            }
            for _ in 0..60 * 11 {
                g.update(&Controls::default());
                g.ship.grace = 1.0;
            }
            for e in g.sector.echoes.iter() {
                let first = e.letters().next().unwrap();
                assert!(!"abcdefghijklmnopqrstuvw".contains(first), "seed {seed}: {:?}", e.text);
            }
        }
    }

    #[test]
    fn a_gate_still_sliding_in_cannot_sweep_up_the_ship() {
        let mut g = game();
        for _ in 0..60 * 58 + 10 {
            g.update(&Controls::default());
            g.ship.grace = 1.0;
        }
        assert_eq!(g.sector.phase, Phase::Portals);
        // park the ship where the first gate is passing right now
        let p = g.sector.portals[0].clone();
        assert!(!p.open());
        g.ship.x = (p.x - 4.0).min(g.w - ship::SHIP_W);
        g.ship.y = p.y + 4.0;
        g.update(&Controls::default());
        assert_eq!(g.state, State::Flight, "no jump while it slides in");
    }

    #[test]
    fn moments_become_cues() {
        let mut g = game();
        g.enemies.push(Enemy::scout(Side::Amber, 60.0, 30.0, 0.0, &mut Rng::new(1)));
        let c = g.enemies[0].aabb().center();
        g.shots.push(Shot::new(c.0, c.1, 0.0, 0.0, Owner::Player));
        g.update(&Controls { dx: 0.0, dy: 0.0, fire: true });
        assert!(g.cues.contains(&Cue::Kill) && g.cues.contains(&Cue::Shot));
        g.cues.clear();
        g.ship.grace = 0.0;
        g.ship_hit(ship::BULLET_DAMAGE);
        g.dash(&Controls::default());
        assert_eq!(g.cues, vec![Cue::ShieldHit, Cue::Dash]);
    }

    #[test]
    fn the_stars_hold_still_in_the_cockpit() {
        let mut g = game();
        g.start_intro();
        g.intro_key();
        g.intro_key();
        g.intro_key();
        g.intro_key();
        let before: Vec<f32> = g.stars.stars.iter().map(|s| s.x).collect();
        for _ in 0..120 {
            g.update(&Controls::default());
        }
        let after: Vec<f32> = g.stars.stars.iter().map(|s| s.x).collect();
        assert_eq!(before, after, "the ship is adrift, not flying");
    }

    #[test]
    fn capsules_buy_from_the_armory_by_typing_its_word() {
        let mut g = game();
        g.collect(Loot::Capsule);
        assert_eq!(g.capsules, 1);
        // too dear: the word isn't on sale
        g.type_letter('b');
        assert_eq!(g.typing.lock, None);
        g.capsules = 5;
        for c in "beam".chars() {
            g.type_letter(c);
        }
        assert!(g.powers.laser && g.capsules == 1, "bought, and paid for");
        assert!(g.cues.contains(&Cue::Bought));
        for _ in 0..20 {
            g.collect(Loot::Capsule);
        }
        assert_eq!(g.capsules, powerup::CAPSULES, "held up to a limit");
    }

    #[test]
    fn sinking_a_big_ship_turns_the_fire_in_the_air_to_shield() {
        let mut g = game();
        g.ship.shield = 0.5;
        g.enemies.push(Enemy::of(Kind::Cruiser, Side::Jade, 100.0, 30.0, 0.0, &mut Rng::new(1)));
        g.update(&Controls::default());
        g.shots.clear();
        g.enemies[0].hp = 1;
        g.enemies[0].shield = 0;
        for k in 0..12 {
            g.shots.push(Shot::new(140.0, 10.0 + k as f32 * 5.0, -1.0, 0.0, Owner::Enemy(Side::Amber)));
        }
        let c = g.enemies[0].aabb().center();
        g.shots.push(Shot::new(c.0, c.1, 0.0, 0.0, Owner::Player));
        let score = g.score;
        g.update(&Controls::default());
        assert!(g.shots.iter().all(|s| s.owner == Owner::Player), "the air is clear");
        assert!(g.cues.contains(&Cue::Cancel));
        assert!((g.ship.shield - 0.62).abs() < 0.01, "{}", g.ship.shield);
        assert!(g.score >= score + 120);
    }

    #[test]
    fn the_more_the_ship_carries_the_dearer_the_armory() {
        let mut g = game();
        let fork = g.shelf[0].clone();
        assert_eq!(g.price(&fork), 2);
        for k in [PowerUp::Spread, PowerUp::Rapid, PowerUp::Laser] {
            g.powers.take(k, (g.ship.x, g.ship.y));
        }
        assert_eq!(g.price(&fork), 3);
    }

    #[test]
    fn a_flagship_part_takes_the_hits_until_it_is_shot_off() {
        let mut g = game();
        g.enemies.push(Enemy::flagship(Side::Amber, 60.0, g.h, g.w, 1, &mut Rng::new(1)));
        g.update(&Controls::default());
        g.shots.clear();
        let hp = g.enemies[0].hp;
        let k = g.enemies[0].parts.iter().position(|p| p.kind == enemy::PartKind::Hangar).unwrap();
        let hits = g.enemies[0].parts[k].hp;
        for _ in 0..hits {
            let (x, y) = g.enemies[0].part_center(k);
            g.shots.push(Shot::new(x, y, 0.0, 0.0, Owner::Player));
            g.update(&Controls::default());
            g.ship.grace = 1.0;
        }
        let e = &g.enemies[0];
        assert!(!e.parts[k].live(), "shot off");
        assert_eq!(e.hp, hp - e.max_hp / 10, "taking a tenth of the hull with it");
        assert!(g.drops.iter().any(|d| d.kind == Loot::Capsule), "and leaving a capsule");
        // now the same spot hits the hull
        let (x, y) = g.enemies[0].part_center(k);
        g.shots.push(Shot::new(x, y, 0.0, 0.0, Owner::Player));
        g.update(&Controls::default());
        assert_eq!(g.enemies[0].hp, hp - g.enemies[0].max_hp / 10 - 1);
    }

    #[test]
    fn crawlers_hold_to_the_rock_and_climb_the_outcrops() {
        let mut g = game();
        g.terrain = terrain::Terrain::new(4, &mut Rng::new(4));
        g.terrain.h = g.h;
        for ceiling in [true, false] {
            let mut e = Enemy::of(Kind::Crawler, Side::Jade, g.w - 20.0, 40.0, 0.0, &mut Rng::new(1));
            e.ceiling = ceiling;
            g.enemies.push(e);
        }
        let mut worst: f32 = 0.0;
        for t in 0..60 * 4 {
            g.update(&Controls::default());
            g.ship.grace = 1.0;
            for e in g.enemies.iter().filter(|e| e.kind == Kind::Crawler) {
                let (top, bottom) = g.terrain.depth(e.x + 4.0);
                let off = if e.ceiling { e.y - top } else { g.h - bottom - 6.0 - e.y };
                if t > 30 {
                    worst = worst.max(off.abs());
                }
            }
        }
        assert!(worst < 8.0, "on the rock: {worst}");
        assert!(g.enemies.iter().any(|e| e.kind == Kind::Crawler), "still crawling");
    }

    #[test]
    fn what_is_out_there_comes_before_the_armory() {
        let mut g = game();
        g.capsules = 8;
        g.pods.push(Pod::new(9, PowerUp::Rapid, "frog", 120.0, 40.0));
        g.type_letter('f');
        assert_eq!(g.typing.lock, Some(9), "the pod, not the fork on the shelf");
        g.drop_lock();
        g.pods.clear();
        g.type_letter('f');
        assert_eq!(g.typing.lock, Some(SHELF_ID), "with no pod, the shelf");
    }

    #[test]
    fn a_carrier_shot_down_leaves_a_drop_the_pilot_can_fly_into() {
        let mut g = game();
        g.enemies.push(Enemy::of(Kind::Carrier, Side::Jade, 100.0, 30.0, 0.0, &mut Rng::new(1)));
        g.enemies[0].hp = 1;
        let c = g.enemies[0].aabb().center();
        g.shots.push(Shot::new(c.0, c.1, 0.0, 0.0, Owner::Player));
        g.update(&Controls::default());
        assert_eq!(g.drops.iter().filter(|d| d.kind != Loot::Capsule).count(), 2, "a carrier always drops, and a cell besides");
        assert_eq!(g.drops.iter().filter(|d| d.kind == Loot::Capsule).count(), 1, "and a capsule");
        g.drops.retain(|d| d.kind != Loot::Capsule);
        g.drops.truncate(1);
        let d = g.drops[0].clone();
        g.ship.x = d.x - 6.0;
        g.ship.y = d.y - 3.0;
        let pods = g.stats.pods;
        g.update(&Controls::default());
        assert!(g.drops.is_empty() && g.stats.pods == pods + 1, "flown into, collected");
    }

    #[test]
    fn the_fleet_keeps_to_the_open_tunnel_but_jammers_go_under_the_rock() {
        let mut checked = 0;
        let mut jammer_rows: Vec<f32> = Vec::new();
        for seed in 0..6 {
            let mut g = Game::new(seed);
            g.resize(96, 22);
            g.start_at(5);
            for _ in 0..60 * 90 {
                g.ship.grace = 1.0;
                g.ship.shield = 1.0;
                g.update(&Controls::default());
                if g.state != State::Flight {
                    break;
                }
                for e in g.enemies.iter().filter(|e| e.hp > 0 && e.x > 0.0 && e.x + e.kind.size().0 < g.w) {
                    let (w, h) = e.kind.size();
                    if e.kind == Kind::Jammer {
                        jammer_rows.push(e.y / g.h);
                        continue;
                    }
                    if e.kind.in_rock() {
                        continue;
                    }
                    let (top, bottom) = g.terrain.band(e.x, e.x + w);
                    // where the passage is narrower than the ship it keeps to the middle
                    if g.h - top - bottom < h + 2.0 {
                        continue;
                    }
                    assert!(e.y >= top - 0.01 && e.y + h <= g.h - bottom + 0.01, "{:?} in the rock: y {}..{} with rock to {top} and from {}", e.kind, e.y, e.y + h, g.h - bottom);
                    checked += 1;
                }
            }
        }
        assert!(checked > 10_000, "{checked}");
        // jammers lurk at the edges and swing well out
        assert!(!jammer_rows.is_empty());
        assert!(jammer_rows.iter().any(|&r| !(0.02..=0.85).contains(&r)), "at the edge");
        assert!(jammer_rows.iter().any(|&r| (0.3..0.6).contains(&r)), "and out in the tunnel");
    }

    #[test]
    fn mines_pods_and_drops_hang_in_the_tunnel_and_pass_with_it() {
        let mut g = game();
        g.enemies.push(Enemy::of(Kind::Mine, Side::Jade, 120.0, 20.0, 0.0, &mut Rng::new(1)));
        g.pods.push(Pod::new(5, PowerUp::Spread, "fork", 130.0, 10.0));
        g.drops.push(Drop::at(Loot::Power(PowerUp::Rapid), 140.0, 30.0));
        let at = |g: &Game| (g.enemies[0].x, g.pods[0].x, g.drops[0].x);
        let before = at(&g);
        let scroll = g.terrain.scroll;
        for _ in 0..60 {
            g.ship.grace = 1.0;
            g.update(&Controls::default());
        }
        let moved = g.terrain.scroll - scroll;
        assert!(moved > 10.0);
        let after = at(&g);
        for (a, b) in [(before.0, after.0), (before.1, after.1), (before.2, after.2)] {
            assert!((a - b - moved).abs() < 0.01, "moved {} with the tunnel's {moved}", a - b);
        }
        // a locked pod hangs there too: the word has to be typed in time
        g.type_letter('f');
        let (x, scroll) = (g.pods[0].x, g.terrain.scroll);
        g.update(&Controls::default());
        assert!((x - g.pods[0].x - (g.terrain.scroll - scroll)).abs() < 0.01);
    }

    #[test]
    fn a_minelayer_sows_a_field_that_stays_where_it_was_laid() {
        let mut g = game();
        g.start_at(3);
        g.flow.settle();
        g.enemies.clear();
        g.enemies.push(Enemy::of(Kind::Minelayer, Side::Amber, g.w + 2.0, g.h / 2.0, g.w * 0.8, &mut Rng::new(3)));
        let mut rows = Vec::new();
        for _ in 0..60 * 10 {
            g.ship.grace = 1.0;
            g.ship.shield = 1.0;
            g.update(&Controls::default());
            g.enemies.retain(|e| matches!(e.kind, Kind::Minelayer | Kind::Mine));
            rows.extend(g.enemies.iter().filter(|e| e.kind == Kind::Minelayer).map(|e| e.y));
        }
        let mines = g.enemies.iter().filter(|e| e.kind == Kind::Mine).count();
        assert!(mines >= 5, "{mines} mines");
        assert!(g.cues.contains(&Cue::Lay) || mines > 0);
        let (lo, hi) = rows.iter().fold((f32::MAX, f32::MIN), |a, &y| (a.0.min(y), a.1.max(y)));
        assert!(hi - lo > g.h * 0.4, "it sweeps the tunnel: {lo}..{hi}");
        // its mines spread back along the tunnel behind it
        let xs: Vec<f32> = g.enemies.iter().filter(|e| e.kind == Kind::Mine).map(|e| e.x).collect();
        let spread = xs.iter().fold(f32::MIN, |a, &x| a.max(x)) - xs.iter().fold(f32::MAX, |a, &x| a.min(x));
        assert!(spread > 60.0, "{spread}");
    }

    /// A sector-3 game with nothing in it but `kinds` (the war's own arrivals
    /// cleared each tick), the ship kept safe and far back unless moved.
    fn only(g: &mut Game, keep: &[Kind]) {
        g.ship.grace = 1.0;
        g.ship.shield = 1.0;
        g.update(&Controls::default());
        g.enemies.retain(|e| keep.contains(&e.kind));
    }

    fn sector(n: u32) -> Game {
        let mut g = game();
        g.start_at(n);
        g.flow.settle();
        g.enemies.clear();
        g.spawner.hush();
        g
    }

    #[test]
    fn a_lander_comes_down_on_the_rock_stays_with_it_and_sends_missiles() {
        let mut g = sector(3);
        for ceiling in [true, false] {
            let mut e = Enemy::of(Kind::Lander, Side::Amber, g.w + 2.0, g.h / 2.0, g.w * 0.8, &mut Rng::new(2));
            e.ceiling = ceiling;
            g.enemies.push(e);
        }
        let mut missiles = 0;
        for _ in 0..60 * 4 {
            only(&mut g, &[Kind::Lander]);
            missiles = missiles.max(g.shots.iter().filter(|s| s.bolt == Bolt::Missile && s.owner != Owner::Player).count());
        }
        assert_eq!(g.enemies.iter().filter(|e| e.landed()).count(), 2, "both down");
        for e in &g.enemies {
            let (top, bottom) = g.terrain.band(e.x + 1.0, e.x + 11.0);
            let off = if e.ceiling { e.y - top } else { g.h - bottom - 8.0 - e.y };
            assert!(off.abs() < 1.0, "on its rock: {off}");
        }
        assert!(missiles > 0, "missiles away");
        // down, it passes with the tunnel
        let x = g.enemies[0].x;
        only(&mut g, &[Kind::Lander]);
        assert!(x - g.enemies[0].x > 0.2, "anchored to the rock");
    }

    #[test]
    fn a_lander_missile_comes_after_the_ship_and_can_be_shot_down() {
        let mut g = sector(2);
        let (sx, sy) = g.ship.center();
        g.shots.push(Shot::new(sx + 80.0, sy - 30.0, -10.0, 0.0, Owner::Enemy(Side::Jade)).with(Bolt::Missile));
        for _ in 0..30 {
            only(&mut g, &[]);
        }
        let m = g.shots.iter().find(|s| s.bolt == Bolt::Missile).expect("still flying");
        assert!(m.vy > 5.0, "turning down toward the ship: {}", m.vy);
        let (mx, my) = (m.x, m.y);
        g.shots.push(Shot::new(mx - 1.0, my, 0.0, 0.0, Owner::Player));
        let score = g.score;
        only(&mut g, &[]);
        assert!(!g.shots.iter().any(|s| s.bolt == Bolt::Missile && !s.spent), "shot down");
        assert!(g.score > score);
    }

    #[test]
    fn a_pylon_pair_raises_a_field_that_stops_the_ship_and_shots_until_one_falls() {
        let mut g = sector(2);
        let hold = g.w * 0.6;
        for ceiling in [true, false] {
            let mut e = Enemy::of(Kind::Pylon, Side::Jade, g.w + 2.0, 0.0, hold, &mut Rng::new(2));
            (e.ceiling, e.link) = (ceiling, 7);
            g.enemies.push(e);
        }
        let mut live = None;
        for _ in 0..60 * 12 {
            only(&mut g, &[Kind::Pylon]);
            if let Some(f) = g.fields().into_iter().find(|f| f.3) {
                live = Some(f);
                break;
            }
        }
        let (x, y0, y1, _) = live.expect("the field comes up");
        assert!(y1 - y0 > g.h * 0.5, "across the tunnel: {y0}..{y1}");
        // a shot into it breaks on it
        let y = (y0 + y1) / 2.0;
        g.shots.push(Shot::new(x - 3.0, y, SHOT_SPEED, 0.0, Owner::Player));
        only(&mut g, &[Kind::Pylon]);
        assert!(!g.shots.iter().any(|s| s.owner == Owner::Player && s.x > x), "stopped at the field");
        // the ship flown into it is hurt
        g.ship.x = x - ship::SHIP_W / 2.0;
        g.ship.y = y - ship::SHIP_H / 2.0;
        (g.ship.grace, g.ship.shield) = (0.0, 1.0);
        g.update(&Controls::default());
        assert!(g.ship.shield < 1.0, "the field hurts");
        // one pylon down: no field
        g.enemies[0].hp = 0;
        g.ship.x = 4.0;
        only(&mut g, &[Kind::Pylon]);
        assert!(g.fields().is_empty());
    }

    #[test]
    fn a_puffer_swells_as_the_ship_comes_near_and_throws_out_spines() {
        let mut g = sector(2);
        let (sx, sy) = g.ship.center();
        g.enemies.push(Enemy::of(Kind::Puffer, Side::Amber, sx + 30.0, sy - 5.0, 0.0, &mut Rng::new(2)));
        let mut puff: f32 = 0.0;
        let mut spines = 0;
        for _ in 0..60 * 3 {
            only(&mut g, &[Kind::Puffer]);
            if let Some(e) = g.enemies.first() {
                puff = puff.max(e.puff);
                // set off: the ship backs away (a ram would sink it)
                if e.puff > 0.0 {
                    g.ship.x = 2.0;
                }
            }
            spines = spines.max(g.shots.iter().filter(|s| s.owner != Owner::Player).count());
        }
        assert!(puff >= 1.0, "puffed up: {puff}");
        assert!(spines >= SPINES - 2, "spines all round: {spines}");
        // far from the ship, one stays small
        let mut g = sector(2);
        g.enemies.push(Enemy::of(Kind::Puffer, Side::Amber, g.w - 20.0, 4.0, 0.0, &mut Rng::new(2)));
        g.ship.y = g.h - ship::SHIP_H;
        for _ in 0..60 {
            only(&mut g, &[Kind::Puffer]);
        }
        assert_eq!(g.enemies[0].puff, 0.0);
    }

    #[test]
    fn catchers_throw_their_ball_across_and_it_flies_loose_when_one_falls() {
        let mut g = sector(3);
        let keep = [Kind::Catcher, Kind::Flail];
        let mut rng = Rng::new(2);
        for ceiling in [true, false] {
            let y = if ceiling { g.h * 0.1 } else { g.h * 0.9 - 10.0 };
            let mut e = Enemy::of(Kind::Catcher, Side::Amber, g.w * 0.8, y, g.w * 0.8, &mut rng);
            (e.ceiling, e.link) = (ceiling, 9);
            g.enemies.push(e);
        }
        let mut ball = Enemy::of(Kind::Flail, Side::Amber, g.w * 0.8, g.h * 0.2, 0.0, &mut rng);
        ball.link = 9;
        g.enemies.push(ball);
        let (mut lo, mut hi, mut left) = (f32::MAX, f32::MIN, f32::MAX);
        for _ in 0..60 * 4 {
            only(&mut g, &keep);
            let b = g.enemies.iter().find(|e| e.kind == Kind::Flail).unwrap();
            (lo, hi, left) = (lo.min(b.y), hi.max(b.y), left.min(b.x));
        }
        let gap = g.enemies.iter().filter(|e| e.kind == Kind::Catcher).map(|e| e.y).fold(f32::MIN, f32::max) - g.enemies.iter().filter(|e| e.kind == Kind::Catcher).map(|e| e.y).fold(f32::MAX, f32::min);
        // from under the high claws to over the low ones
        assert!(hi - lo > gap - 22.0, "from one to the other: {lo}..{hi} ({gap})");
        assert!(g.w * 0.8 - left > enemy::FLAIL_SWING * 0.7, "bowed out toward the ship: {left}");
        // one catcher down: the ball flies off loose
        g.enemies.iter_mut().find(|e| e.kind == Kind::Catcher).unwrap().hp = 0;
        only(&mut g, &keep);
        let x = g.enemies.iter().find(|e| e.kind == Kind::Flail).unwrap().x;
        for _ in 0..30 {
            only(&mut g, &keep);
        }
        let gone = g.enemies.iter().find(|e| e.kind == Kind::Flail).map_or(f32::MIN, |e| e.x);
        assert!(x - gone > 30.0, "loose: {x} to {gone}");
    }

    #[test]
    fn a_sparker_hurts_only_while_it_discharges() {
        let mut g = sector(2);
        let (sx, sy) = g.ship.center();
        g.enemies.push(Enemy::of(Kind::Sparker, Side::Jade, sx + 8.0, sy - 5.0, 0.0, &mut Rng::new(2)));
        let mut hurt_quiet = false;
        let mut hurt_live = false;
        for _ in 0..60 * 4 {
            let shield = 1.0;
            (g.ship.grace, g.ship.shield) = (0.0, shield);
            let state = g.enemies.first().and_then(|e| e.shock());
            // hold the sparker near the ship
            let (sx, sy) = g.ship.center();
            if let Some(e) = g.enemies.first_mut() {
                (e.x, e.y) = (sx + 6.0, sy - 5.0);
            }
            g.update(&Controls::default());
            g.enemies.retain(|e| e.kind == Kind::Sparker);
            g.shots.clear();
            let hurt = g.ship.shield < shield;
            match state {
                Some(true) => hurt_live |= hurt,
                Some(false) | None => hurt_quiet |= hurt && g.enemies.first().and_then(|e| e.shock()) != Some(true),
            }
        }
        assert!(hurt_live, "its discharge hurts");
        assert!(!hurt_quiet, "quiet, it doesn't");
    }

    #[test]
    fn darters_stop_and_go_and_jellies_glide_between_strokes() {
        for kind in [Kind::Darter, Kind::Jelly] {
            let mut g = sector(1);
            g.enemies.push(Enemy::of(kind, Side::Jade, g.w - 30.0, g.h / 2.0, 0.0, &mut Rng::new(2)));
            let mut speeds = Vec::new();
            let mut last = (g.enemies[0].x, g.enemies[0].y);
            for _ in 0..60 * 3 {
                only(&mut g, &[kind]);
                let Some(e) = g.enemies.first() else { break };
                speeds.push((e.x - last.0).hypot(e.y - last.1) / DT);
                last = (e.x, e.y);
            }
            let fast = speeds.iter().cloned().fold(0.0, f32::max);
            let slow = speeds.iter().cloned().fold(f32::MAX, f32::min);
            assert!(fast > 50.0 && slow < 12.0, "{kind:?}: {slow}..{fast}");
            // abrupt: from near still to fast within a few ticks
            let jump = speeds.windows(4).any(|w| w[0] < 15.0 && w[3] > 45.0);
            assert!(jump, "{kind:?} changes speed suddenly");
        }
    }

    #[test]
    fn an_overheated_gun_stops_firing_missiles_too_but_the_drones_fly_on() {
        let mut g = sector(1);
        g.powers.missiles = true;
        let fire = Controls { fire: true, ..Controls::default() };
        for _ in 0..60 * 8 {
            g.ship.grace = 1.0;
            g.update(&fire);
            if g.ship.overheated {
                break;
            }
        }
        assert!(g.ship.overheated && g.cues.contains(&Cue::Overheat));
        g.shots.clear();
        for _ in 0..60 {
            g.ship.grace = 1.0;
            g.update(&fire);
        }
        assert!(g.shots.iter().all(|s| s.owner != Owner::Player), "nothing from the gun or the racks while it vents");
        // cooled right down, it fires again
        for _ in 0..60 * 4 {
            g.update(&Controls::default());
        }
        assert!(!g.ship.overheated);
        g.update(&fire);
        assert!(g.shots.iter().any(|s| s.owner == Owner::Player));
    }

    #[test]
    fn a_cadet_gun_runs_cooler_than_an_aces() {
        let time_to_overheat = |level: Level| {
            let mut g = sector(1);
            g.set_level(level);
            let fire = Controls { fire: true, ..Controls::default() };
            (0..60 * 20).position(|_| {
                g.ship.grace = 1.0;
                g.update(&fire);
                g.ship.overheated
            })
        };
        let (cadet, ace) = (time_to_overheat(Level::Cadet).unwrap(), time_to_overheat(Level::Ace).unwrap());
        assert!(cadet as f32 > ace as f32 * 1.5, "cadet {cadet} ticks, ace {ace}");
    }

    fn signal(text: &'static str) -> intercept::Signal {
        intercept::Signal { id: intercept::FIRST_ID + 77, text, progress: 0, locked: false, flash: 0.0 }
    }

    #[test]
    fn typing_a_ships_signal_sends_letters_at_it_and_sinks_it_into_the_rock() {
        let mut g = sector(2);
        let mut e = Enemy::gunship(Side::Jade, g.w * 0.6, g.h * 0.3, g.w * 0.6, &mut Rng::new(1));
        (e.signal, e.rolled) = (Some(signal("fire")), true);
        let points = e.points();
        g.enemies.push(e);
        let score = g.score;
        for c in "fir".chars() {
            g.type_letter(c);
        }
        assert_eq!(g.letters.len(), 3, "a letter each, flying");
        assert_eq!(g.typing.lock, Some(intercept::FIRST_ID + 77));
        g.type_letter('e');
        // the letters fly; the last one sinks it
        let mut sunk = false;
        let mut crashed = false;
        for _ in 0..60 * 6 {
            only(&mut g, &[Kind::Gunship]);
            sunk |= g.cues.contains(&Cue::Sunk);
            crashed |= g.cues.contains(&Cue::Crash);
            g.cues.clear();
        }
        assert!(sunk && crashed, "sunk {sunk}, crashed {crashed}");
        assert!(g.enemies.is_empty() && g.wrecks.is_empty() && g.letters.is_empty());
        assert!(g.score - score >= (points as f32 * intercept::SINK_BONUS) as u32, "half again for sinking it");
        assert_eq!(g.ship.heat, 0.0, "typing never heats the gun");
    }

    #[test]
    fn an_ironclad_shrugs_off_the_gun_but_its_signal_sinks_it() {
        let mut g = sector(1);
        g.enemies.push(Enemy::of(Kind::Ironclad, Side::Amber, g.w - 40.0, g.h * 0.4, g.w * 0.6, &mut Rng::new(1)));
        let fire = Controls { fire: true, ..Controls::default() };
        let mut warned = false;
        for _ in 0..60 * 3 {
            g.ship.grace = 1.0;
            g.ship.y = g.enemies[0].y + 2.0;
            g.update(&fire);
            warned |= g.cues.contains(&Cue::Warning);
            g.cues.clear();
        }
        let e = &g.enemies[0];
        assert_eq!(e.hp, e.max_hp, "the gun only glances off");
        assert!(warned && g.note.is_some());
        let text = e.signal.as_ref().expect("an ironclad always carries a signal").text;
        assert!(text.len() >= 8, "a long one: {text}");
        for c in text.chars() {
            g.type_letter(c);
        }
        for _ in 0..60 {
            only(&mut g, &[Kind::Ironclad]);
        }
        assert!(g.enemies.is_empty(), "sunk");
    }

    #[test]
    fn a_wreck_takes_down_what_it_falls_through() {
        let mut g = sector(2);
        let mut high = Enemy::gunship(Side::Jade, g.w * 0.6, 4.0, g.w * 0.6, &mut Rng::new(1));
        (high.signal, high.rolled) = (Some(signal("fire")), true);
        g.enemies.push(high);
        // where it comes down: it drifts back with the tunnel as it falls
        g.enemies.push(Enemy::of(Kind::Lancer, Side::Amber, g.w * 0.6 - 24.0, g.h * 0.5, g.w * 0.6 - 24.0, &mut Rng::new(2)));
        for c in "fire".chars() {
            g.type_letter(c);
        }
        let mut lancer_down = false;
        for _ in 0..60 * 4 {
            only(&mut g, &[Kind::Gunship, Kind::Lancer]);
            lancer_down |= !g.enemies.iter().any(|e| e.kind == Kind::Lancer);
        }
        assert!(lancer_down, "crushed by the wreck");
    }

    #[test]
    fn signals_go_to_ships_in_view_never_clashing_with_what_else_can_be_typed() {
        let mut g = sector(4);
        for k in 0..6 {
            let mut e = Enemy::gunship(Side::Jade, g.w - 30.0 - k as f32 * 12.0, 4.0 + k as f32 * 8.0, g.w * 0.6, &mut Rng::new(k));
            e.rolled = false;
            g.enemies.push(e);
        }
        g.enemies.push(Enemy::of(Kind::Cruiser, Side::Amber, g.w - 40.0, g.h * 0.5, g.w * 0.7, &mut Rng::new(9)));
        only(&mut g, &[Kind::Gunship, Kind::Cruiser]);
        let firsts: Vec<char> = g.enemies.iter().filter_map(|e| e.signal.as_ref()).filter_map(|s| s.text.chars().next()).collect();
        let light = g.enemies.iter().filter(|e| e.kind == Kind::Gunship && e.signal.is_some()).count();
        assert!(light <= intercept::MAX_LIGHT);
        assert!(g.enemies.iter().any(|e| e.kind == Kind::Cruiser && e.signal.is_some()), "warships always");
        let mut sorted = firsts.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), firsts.len(), "{firsts:?}");
    }

    #[test]
    fn outcrops_stop_shots_from_both_sides() {
        let mut g = game();
        g.terrain = terrain::Terrain::new(4, &mut Rng::new(4));
        g.terrain.h = g.h;
        // find an outcrop that reaches well in, on screen
        let (x, top) = (0..4000).find_map(|s| {
            g.terrain.scroll = s as f32;
            (20..(g.w / 2.0) as i32 - 20).map(|x| (x as f32 * 2.0 + 1.0, g.terrain.depth(x as f32 * 2.0 + 1.0).0)).find(|d| d.1 > g.terrain.wall() + 5.0)
        }).unwrap();
        g.shots.push(Shot::new(x + 0.5, top - 3.0, 0.0, 0.0, Owner::Player));
        g.shots.push(Shot::new(x + 0.5, top - 3.0, 0.0, 0.0, Owner::Enemy(Side::Jade)));
        g.shots.push(Shot::new(x, top + 20.0, 0.0, 0.0, Owner::Player));
        g.update(&Controls::default());
        assert_eq!(g.shots.len(), 1, "only the shot in the open flies on");
    }

    #[test]
    fn a_shield_soaks_up_shots_until_it_is_shot_away_and_a_bomb_strips_it() {
        let mut g = game();
        g.enemies.push(Enemy::of(Kind::Gunship, Side::Jade, 100.0, 30.0, 100.0, &mut Rng::new(1)).shielded(3));
        let hp = g.enemies[0].hp;
        let ((cx, cy), (rx, _)) = g.enemies[0].shield_ring();
        // a shot at the rim, outside the hull: the shield takes it
        g.shots.push(Shot::new(cx - rx + 3.0, cy, 0.0, 0.0, Owner::Player));
        g.update(&Controls::default());
        assert_eq!((g.enemies[0].shield, g.enemies[0].hp), (2, hp), "the shield, not the hull");
        for _ in 0..2 {
            let c = g.enemies[0].aabb().center();
            g.shots.push(Shot::new(c.0, c.1, 0.0, 0.0, Owner::Player));
            g.update(&Controls::default());
        }
        assert_eq!((g.enemies[0].shield, g.enemies[0].hp), (0, hp), "shot away");
        assert!(g.cues.contains(&Cue::ShieldBreak), "and heard going");
        let c = g.enemies[0].aabb().center();
        g.shots.push(Shot::new(c.0, c.1, 0.0, 0.0, Owner::Player));
        g.update(&Controls::default());
        assert_eq!(g.enemies[0].hp, hp - 1, "then the hull");

        g.enemies[0] = g.enemies[0].clone().shielded(5);
        g.powers.bombs = 1;
        g.bomb();
        assert_eq!(g.enemies.len(), 1, "a bomb takes the shield down, not the ship inside");
        assert_eq!(g.enemies[0].shield, 0);
    }

    #[test]
    fn a_shield_power_up_raises_a_barrier_nothing_gets_through() {
        let mut g = game();
        g.collect(Loot::Power(PowerUp::Shield));
        assert!(g.powers.barrier > 0.0 && g.cues.contains(&Cue::Barrier));
        let (x, y) = g.ship.center();
        for _ in 0..30 {
            g.shots.push(Shot::new(x, y, 0.0, 0.0, Owner::Enemy(Side::Amber)));
            g.update(&Controls::default());
        }
        assert_eq!((g.ship.shield, g.ship.lives), (1.0, 3), "untouched");
        g.powers.barrier = 0.0;
        g.ship.grace = 0.0;
        g.shots.push(Shot::new(x, y, 0.0, 0.0, Owner::Enemy(Side::Amber)));
        g.update(&Controls::default());
        assert!(g.ship.shield < 1.0, "and once it's gone, hits land again");
    }

    #[test]
    fn the_more_the_ship_carries_the_faster_the_tunnel_and_the_war() {
        let mut g = game();
        g.update(&Controls::default());
        let (pace, action) = (g.pace(), g.action());
        for k in [PowerUp::Spread, PowerUp::Spread, PowerUp::Rapid, PowerUp::Laser, PowerUp::Missile, PowerUp::Magnet, PowerUp::Drone, PowerUp::Drone] {
            g.powers.take(k, (g.ship.x, g.ship.y));
        }
        for _ in 0..60 * 3 {
            g.update(&Controls::default());
            g.ship.grace = 1.0;
        }
        let eased = (g.pace(), g.action());
        for _ in 0..60 * 15 {
            g.update(&Controls::default());
            g.ship.grace = 1.0;
        }
        assert!(eased.0 > pace && eased.0 < g.pace(), "it eases in: {pace} {} {}", eased.0, g.pace());
        assert!(g.pace() > pace * 1.4 && g.action() > action * 1.3, "{} {}", g.pace(), g.action());
    }

    #[test]
    fn the_war_breaks_pods_and_seasoned_crews_take_drops() {
        let mut g = game();
        g.pods.push(Pod::new(9, PowerUp::Laser, "laser", 120.0, 40.0));
        let c = g.pods[0].aabb().center();
        for _ in 0..powerup::POD_HP {
            g.shots.push(Shot::new(c.0, c.1, 0.0, 0.0, Owner::Enemy(Side::Jade)));
            g.update(&Controls::default());
        }
        assert!(g.pods.iter().all(|p| p.done || !p.live()), "caught in the crossfire");

        let mut g = game();
        g.enemies.push(Enemy::of(Kind::Gunship, Side::Jade, 100.0, 30.0, 100.0, &mut Rng::new(1)));
        let (x, y) = g.enemies[0].aabb().center();
        g.drops.push(Drop::knocked(PowerUp::Laser, x, y, &mut Rng::new(1)));
        g.drops[0].x = x;
        g.update(&Controls::default());
        assert_eq!(g.drops.len(), 1, "a line ship leaves it");
        g.enemies[0].rank = enemy::Rank::Veteran;
        g.drops[0].x = x;
        g.update(&Controls::default());
        assert!(g.drops.is_empty(), "a veteran takes it");
    }

    #[test]
    fn a_big_hull_is_solid_and_a_bomb_only_dents_a_dreadnought() {
        let mut g = game();
        let (x, y) = (g.ship.x, g.ship.y);
        g.enemies.push(Enemy::of(Kind::Dreadnought, Side::Jade, x - 10.0, y - 2.0, 0.0, &mut Rng::new(1)));
        g.update(&Controls::default());
        assert!(g.ship.shield < 1.0, "flying into it hurts");
        assert!(!g.enemies[0].aabb().overlaps(&g.ship.aabb()), "and the ship is shoved clear");
        assert_eq!(g.enemies.len(), 1, "it shrugs the ram off");

        g.enemies[0].x = g.w * 0.5;
        let hp = g.enemies[0].hp;
        g.powers.bombs = 1;
        g.bomb();
        assert_eq!(g.enemies[0].hp, hp - BOMB_ON_FLAGSHIP, "a bomb takes a heavy blow off it");
        g.enemies[0].hp = 1;
        let c = g.enemies[0].aabb().center();
        g.shots.push(Shot::new(c.0, c.1, 0.0, 0.0, Owner::Player));
        g.update(&Controls::default());
        assert!(g.enemies.iter().all(|e| e.kind != Kind::Dreadnought), "sunk");
        assert!(g.drops.len() >= 3, "two power-ups and a cell at least: {}", g.drops.len());
    }

    #[test]
    fn the_wars_own_kills_leave_nothing() {
        let mut g = game();
        g.enemies.push(Enemy::of(Kind::Carrier, Side::Jade, 100.0, 30.0, 0.0, &mut Rng::new(1)));
        g.enemies[0].hp = 1;
        let c = g.enemies[0].aabb().center();
        g.shots.push(Shot::new(c.0, c.1, 0.0, 0.0, Owner::Enemy(Side::Amber)));
        g.update(&Controls::default());
        assert!(g.drops.is_empty());
    }

    #[test]
    fn a_shield_cell_restores_one_segment() {
        let mut g = game();
        g.ship.shield = 0.5;
        let (x, y) = g.ship.center();
        g.drops.extend(Drop::roll_cell(1.0, x, y, &mut Rng::new(1)));
        g.update(&Controls::default());
        assert!((g.ship.shield - 0.6).abs() < 1e-5, "{}", g.ship.shield);
        assert!(g.cues.contains(&Cue::Cell));
    }
}
