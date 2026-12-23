//! `--demo`: the game plays itself, for an attract screen and the catalog's
//! preview recording. The autopilot plays fair: no invulnerability, and it
//! never peeks at which gate is true. It reads the receiver's verdicts as a
//! player would. It weaves away from fire and beams, slips past big hulls,
//! keeps off the walls, picks up drops, shoots rift maws from outside their
//! pull, types back the enemy signals it can read, fires when there's
//! something ahead and rests the trigger before
//! the gun overheats, waits out force fields while shooting at their pylons, backs off
//! from a crackling sparker and a swinging flail, holds its fire when a pod is in front of it, types echoes and pod
//! words at a human pace, and bombs a crowded screen.

use crate::game::echo::{EchoState, Verdict};
use crate::game::enemy::{Kind, SPARK_REACH};
use crate::game::sector::Phase;
use crate::game::shot::Owner;
use crate::game::typing::Target;
use crate::game::{Game, State};
use crate::input::Controls;

/// One letter every this many ticks: about seven a second.
const TYPE_EVERY: u64 = 8;

/// What the autopilot does this tick.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Moves {
    pub controls: Controls,
    pub letter: Option<char>,
    /// Enter: a bomb in flight, "go on" anywhere else
    pub enter: bool,
    pub dash: bool,
}

#[derive(Default)]
pub struct Autopilot {
    weave: f32,
    /// resting the trigger to let the gun cool
    resting: bool,
}

impl Autopilot {
    pub fn moves(&mut self, game: &Game) -> Moves {
        let mut m = Moves::default();
        match game.state {
            State::Intro | State::Cockpit => m.enter = true,
            State::Map => m.enter = game.state_t > 2.5,
            State::Over => m.enter = game.state_t > 7.0,
            // let the welcome play out, then a while on the summary
            State::Home => m.enter = game.state_t > crate::game::home::summary_at() + 4.0,
            State::Credits => m.enter = game.state_t > 20.0,
            State::Turn => {}
            State::Flight => self.fly(game, &mut m),
        }
        m
    }

    fn fly(&mut self, game: &Game, m: &mut Moves) {
        self.weave += 0.02;
        let ship = game.ship.aabb();
        let (sx, sy) = game.ship.center();
        // where it would like to be: mid-field, weaving gently, unless there's
        // something to fetch or a gate to fly into
        let mut want = (game.w * 0.18, game.h / 2.0 + self.weave.sin() * game.h * 0.25);
        if let Some(d) = game.drops.iter().filter(|d| d.x > sx - 4.0).min_by(|a, b| a.x.total_cmp(&b.x)) {
            want = (want.0.max(d.x - 30.0), d.y + 3.0);
        }
        if game.sector.phase == Phase::Portals {
            if let Some(p) = self.pick_gate(game) {
                want = (p.x + 6.0, p.y + 10.0);
            }
        }
        // a rift maw: line up and shoot it from outside its pull; inside,
        // back away from it
        let maw = game.maws.iter().filter(|m| m.x < game.w).min_by(|a, b| a.x.total_cmp(&b.x));
        if let Some(m) = maw {
            want.1 = m.y;
        }
        let mut dy = (want.1 - sy).clamp(-8.0, 8.0) / 8.0;
        let mut dx = (want.0 - sx).clamp(-8.0, 8.0) / 8.0;
        if let Some(m) = maw {
            let near = crate::game::warp::REACH * 0.85;
            if (m.x - sx).hypot(m.y - sy) < near {
                dx = -1.0;
                dy = if m.y > sy { -1.0 } else { 1.0 };
            }
        }
        // threats: enemy fire ahead on its row, and beams along it
        let mut danger: Option<f32> = None;
        for s in game.shots.iter().filter(|s| s.owner != Owner::Player) {
            let ahead = s.x - ship.x1;
            if (-6.0..60.0).contains(&ahead) && (s.y - sy).abs() < 9.0 {
                danger = Some(danger.map_or(s.y, |d: f32| if (d - sy).abs() < (s.y - sy).abs() { d } else { s.y }));
                if ahead < 14.0 && (s.y - sy).abs() < 5.0 {
                    m.dash = true;
                }
            }
        }
        for b in game.enemies.iter().filter_map(|e| e.beam()) {
            if (b.y - sy).abs() < 9.0 {
                danger = Some(b.y);
            }
        }
        if let Some(y) = danger {
            dy = if y > sy { -1.0 } else { 1.0 };
        }
        // the swinging ball: out of its way
        for e in game.enemies.iter().filter(|e| e.kind == Kind::Flail && e.hp > 0) {
            let (fx, fy) = e.aabb().center();
            if (-10.0..50.0).contains(&(fx - ship.x1)) && (fy - sy).abs() < 14.0 {
                dy = if fy > sy { -1.0 } else { 1.0 };
            }
        }
        // a sparker crackling or discharging: keep away from it
        for e in game.enemies.iter().filter(|e| e.hp > 0 && e.shock().is_some()) {
            let (cx, cy) = e.aabb().center();
            if (cx - sx).hypot(cy - sy) < SPARK_REACH + 18.0 {
                dx = if cx > sx { -1.0 } else { 1.0 };
                dy = if cy > sy { -1.0 } else { 1.0 };
            }
        }
        // a force field ahead: line up on its low pylon to shoot it, and
        // hold back while the field is up
        if let Some(&(x, _, y1, live)) = game.fields().iter().filter(|f| f.0 > ship.x1 - 2.0).min_by(|a, b| a.0.total_cmp(&b.0)) {
            if x - ship.x1 < 70.0 {
                dy = ((y1 + 4.0 - sy).clamp(-8.0, 8.0) / 8.0).clamp(-1.0, 1.0);
                if x - ship.x1 < 26.0 && (live || x - ship.x1 < 12.0) {
                    dx = -1.0;
                }
            }
        }
        // a big hull bearing down on its row: slip past on the roomier side
        for e in game.enemies.iter().filter(|e| e.kind.big() && e.hp > 0) {
            let b = e.aabb();
            if b.x0 - ship.x1 < 40.0 && b.x1 > ship.x0 && b.y0 - 6.0 < ship.y1 && b.y1 + 6.0 > ship.y0 {
                // the side it's already on, unless that side is too narrow
                let above = sy < (b.y0 + b.y1) / 2.0;
                let (room_up, room_down) = (b.y0 > 14.0, game.h - b.y1 > 14.0);
                dy = if (above && room_up) || !room_down { -1.0 } else { 1.0 };
            }
        }
        // an outcrop ahead: steer for the gap beside it
        let (mut ahead_top, mut ahead_bottom) = (0.0f32, 0.0f32);
        for k in 0..10 {
            let (t, d) = game.terrain.depth(ship.x0 + k as f32 * 4.0);
            ahead_top = ahead_top.max(t);
            ahead_bottom = ahead_bottom.max(d);
        }
        if ahead_top > game.terrain.wall() + 1.0 && ship.y0 < ahead_top + 4.0 {
            dy = 1.0;
        } else if ahead_bottom > game.terrain.wall() + 1.0 && ship.y1 > game.h - ahead_bottom - 4.0 {
            dy = -1.0;
        }
        // and the walls
        let (top, bottom) = game.terrain.depth(ship.x1);
        if ship.y0 < top + 3.0 {
            dy = dy.max(0.6);
        } else if ship.y1 > game.h - bottom - 3.0 {
            dy = dy.min(-0.6);
        }
        // hold fire when a pod is in the line of fire
        let pod_ahead = game.pods.iter().any(|p| p.x > sx && (p.y + 3.0 - sy).abs() < 7.0);
        // feather the trigger: rest it before the gun overheats, until it's cool
        if game.ship.heat > 0.85 {
            self.resting = true;
        } else if game.ship.heat < 0.3 {
            self.resting = false;
        }
        // and with nothing in front to shoot, let it cool
        let target = game.enemies.iter().any(|e| e.hp > 0 && !e.kind.armored() && e.x > sx && e.x < game.w && (e.aabb().center().1 - sy).abs() < 24.0) || game.maws.iter().any(|m| m.x > sx && m.x < game.w);
        m.controls = Controls { dx, dy, fire: target && !pod_ahead && !self.resting };
        let crowd = game.enemies.iter().filter(|e| e.x < game.w).count();
        m.enter = crowd >= 7 && game.powers.bombs > 0;
        if game.tick.is_multiple_of(TYPE_EVERY) {
            m.letter = self.next_letter(game);
        }
    }

    /// The next letter of what it's typing: the locked target, or else the
    /// nearest one on screen (pods first: power before story).
    fn next_letter(&self, game: &Game) -> Option<char> {
        if let Some(id) = game.typing.lock {
            let echo = game.sector.echoes.iter().find(|e| e.id == id).and_then(Target::next_letter);
            let pod = game.pods.iter().find(|p| p.id == id).and_then(Target::next_letter);
            let shelf = game.shelf.iter().find(|s| s.id() == id).and_then(Target::next_letter);
            let signal = game.enemies.iter().find(|e| e.live() && e.id() == id).and_then(Target::next_letter);
            if let Some(c) = echo.or(pod).or(shelf).or(signal) {
                return Some(c);
            }
        }
        let edge = game.w - 2.0;
        let pod = game.pods.iter().filter(|p| p.live() && p.x < edge).min_by(|a, b| a.x.total_cmp(&b.x));
        if let Some(p) = pod {
            return Target::next_letter(p);
        }
        // an enemy's signal, once near enough to read: the nearest
        let me = game.ship.center();
        let signal = game.enemies.iter().filter(|e| e.live() && e.x < edge && crate::game::intercept::clarity(me, e.aabb().center()) > 0.6).min_by(|a, b| a.x.total_cmp(&b.x));
        if let Some(e) = signal {
            return Target::next_letter(e);
        }
        // shopping: the dearest thing it can afford and hasn't got
        let owned = game.powers.owned();
        let buy = game.shelf.iter().filter(|s| game.capsules >= game.price(s) && !owned[s.kind.index()]).max_by_key(|s| s.cost());
        if let Some(s) = buy {
            return s.next_letter();
        }
        game.sector.echoes.iter().filter(|e| e.live() && e.x < edge).min_by(|a, b| a.x.total_cmp(&b.x)).and_then(Target::next_letter)
    }

    /// A gate to fly into, judged only by what the receiver says: a steady
    /// echo's gate, else one not ruled out (named first), once settled.
    fn pick_gate<'a>(&self, game: &'a Game) -> Option<&'a crate::game::sector::Portal> {
        let s = &game.sector;
        let verdict = |p: &crate::game::sector::Portal| s.named(p).map(|e| e.verdict());
        let analysing = s.echoes.iter().any(|e| e.state == EchoState::Decoded && e.verdict() == Verdict::Pending);
        let steady = s.portals.iter().find(|p| verdict(p) == Some(Verdict::Steady));
        // wait for an analysis that's about to finish rather than guess
        if steady.is_none() && analysing {
            return None;
        }
        steady
            .or_else(|| s.portals.iter().find(|p| verdict(p) == Some(Verdict::Pending)))
            .or_else(|| s.portals.iter().find(|p| verdict(p) != Some(Verdict::Jammed)))
            .filter(|p| p.open())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The autopilot, playing fair, gets somewhere: it scores, decodes, and
    /// jumps through gates, over ten minutes of play from sector 1.
    #[test]
    fn the_autopilot_plays_a_real_game() {
        let mut g = Game::new(5);
        g.resize(96, 22);
        g.start_at(1);
        let mut pilot = Autopilot::default();
        let mut jumps = 0;
        for _ in 0..60 * 60 * 10 {
            let m = pilot.moves(&g);
            if let Some(c) = m.letter {
                g.type_letter(c);
            }
            if m.dash {
                g.dash(&m.controls);
            }
            if m.enter {
                match g.state {
                    State::Flight => g.bomb(),
                    State::Map => g.fly_on(),
                    State::Over | State::Home => g.restart(),
                    _ => {}
                }
            }
            let before = g.state;
            g.update(&m.controls);
            if before == State::Flight && g.state == State::Turn {
                jumps += 1;
            }
            g.cues.clear();
        }
        println!("ten minutes: {jumps} jumps, {} true, {} echoes, {} kills, score {}, state {:?}", g.stats.true_jumps, g.stats.echoes, g.stats.kills, g.score, g.state);
        assert!(jumps >= 3, "only {jumps} jumps in ten minutes");
        assert!(g.stats.echoes > 0 || jumps > 3);
    }

    /// Not a check: a survey. The autopilot (which types, claims and
    /// catches) flies five minutes from sector 1 on 30 seeds: how much does
    /// it carry, how soon, and how often does it lose a life? Run with
    /// `cargo test --release autopilot_survey -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn autopilot_survey() {
        let n = 30;
        let (mut lost, mut held, mut jumps, mut secs, mut kills, mut to4) = (0, 0.0, 0, 0.0, 0, 0.0);
        for seed in 0..n {
            let mut g = Game::new(seed);
            g.resize(96, 22);
            g.start_at(1);
            let mut pilot = Autopilot::default();
            let mut flown = 0.0;
            let mut got4 = None;
            for _ in 0..60 * 60 * 5 {
                if g.powers.held() >= 4 && got4.is_none() { got4 = Some(flown); }
                if g.state == State::Flight { flown += 1.0 / 60.0; }
                let m = pilot.moves(&g);
                if let Some(c) = m.letter { g.type_letter(c); }
                if m.dash { g.dash(&m.controls); }
                if m.enter {
                    match g.state {
                        State::Flight => g.bomb(),
                        State::Map => g.fly_on(),
                        _ => {}
                    }
                }
                let (lives, before) = (g.ship.lives, g.state);
                g.update(&m.controls);
                if g.state == State::Flight { secs += 1.0 / 60.0; held += g.powers.held() as f32 / 60.0; }
                if g.ship.lives < lives || (before == State::Flight && g.state == State::Over) { lost += 1; }
                if before == State::Flight && g.state == State::Turn { jumps += 1; }
                g.cues.clear();
                if g.state == State::Over { break; }
            }
            kills += g.stats.kills;
            to4 += got4.unwrap_or(flown);
        }
        println!("autopilot: {:.0} s flown, {:.1} power-ups held on average, {:.2} lives lost a minute, {:.1} jumps, {:.0} kills a run, {:.0} s to hold four", secs / n as f32, held / secs, lost as f32 / (secs / 60.0), jumps as f32 / n as f32, kills as f32 / n as f32, to4 / n as f32);
    }
}
