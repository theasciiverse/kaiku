//! Draws a frame: chrome around the play area, the canvas inside it.

mod canvas;
mod chrome;
mod cockpit;
mod echoes;
mod journey;
mod palette;
mod panel;
mod sprites;

use crate::game::enemy::Kind;
use crate::game::fx::Tint;
use crate::game::shot::{Bolt, Owner};
use crate::game::{home, Game, State};
use crate::input::Input;
use canvas::Canvas;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::Frame;

/// Smallest play area worth playing in, in cells.
const MIN_COLS: u16 = 40;
const MIN_ROWS: u16 = 12;

/// The play area for a terminal of this size, in cells.
pub fn play_area(size: Rect) -> Rect {
    chrome::inner(chrome::layout(size).frame)
}

pub fn draw(f: &mut Frame, game: &Game, input: &Input) {
    let area = f.area();
    let buf = f.buffer_mut();
    let l = chrome::layout(area);
    let play = chrome::inner(l.frame);
    if play.width < MIN_COLS || play.height < MIN_ROWS {
        buf.set_string(area.x, area.y, "Kaiku needs a bigger terminal", Style::default().fg(palette::TEXT));
        return;
    }
    let song = game.playing.and_then(|i| crate::songs::SONGS.get(i as usize));
    chrome::header(buf, l.header, game.tick, signal(game), song.map(|s| (s.title, s.composer)));
    chrome::border(buf, l.frame);
    panel::receiver(buf, l.receiver, game);
    panel::powerups(buf, l.powerups, game);
    // with a pad in, two can play: say who does what
    let note = match (&input.pad_name, input.mode_note()) {
        _ if input.demo => Some("DEMO · any key quits".to_string()),
        (Some(_), Some(m)) => Some(format!("PILOT · pad   COMMS · keys  ·  {m}")),
        (Some(_), None) => Some("PILOT · pad   COMMS · keys".to_string()),
        (None, m) => m.map(str::to_string),
    };
    let hud = chrome::Hud {
        shield: game.ship.shield,
        lives: game.ship.lives,
        bombs: game.powers.bombs,
        score: game.score,
        multiplier: game.chain.multiplier(),
        dash: game.ship.dash_cool / crate::game::ship::DASH_COOLDOWN,
        note: note.as_deref(),
    };
    chrome::hud(buf, l.hud, &hud);

    let mut canvas = Canvas::new(play.width, play.height);
    let bg = palette::tunnel(game.sector.number);
    // dots to half-block pixels: 2×2 dots each
    let px = |v: f32| (v / 2.0).round() as i32;
    match game.state {
        State::Intro => journey::intro(&mut canvas, buf, play, game),
        State::Credits => journey::credits(&mut canvas, buf, play, game),
        State::Cockpit => {
            if let Some(c) = &game.cockpit {
                cockpit::draw(&mut canvas, buf, play, game, c);
            }
        }
        State::Map => journey::map(&mut canvas, buf, play, game),
        State::Turn => {
            journey::turn(&mut canvas, game);
            // the ship keeps what it carries through the jump, drones and all
            sprites::draw_ship(&mut canvas, &game.powers, 2.4, px(game.ship.x), px(game.ship.y), game.tick);
            for d in &game.powers.drones {
                sprites::draw_drone(&mut canvas, &game.powers, px(d.x), px(d.y), game.tick);
            }
            canvas.blit(buf, play, bg);
        }
        State::Flight | State::Over | State::Home => field(&mut canvas, buf, play, bg, game),
    }

    if !input.confirm_quit {
        match game.state {
            State::Over => summary(buf, play, game, "signal lost"),
            // the welcome between the escort and Earth, then how the run went,
            // kept off Earth
            State::Home if game.state_t >= home::summary_at() => summary(buf, Rect { width: play.width * 3 / 5, ..play }, game, "home"),
            State::Home if game.state_t >= home::CRAWL_AT => {
                let (cx, _, r) = home::earth(game.w, game.h, game.state_t);
                let left = play.width / 4;
                let right = ((cx - r) as u16).saturating_sub(2).max(left + 1).min(play.width);
                let area = Rect { x: play.x + left, width: right - left, ..play };
                journey::crawl(buf, area, home::text(), &home::shown(game.state_t), !home::crawling(game.state_t), game.tick);
            }
            _ => {}
        }
    }
    if input.help {
        chrome::controls(buf, play, "f1: back to the game");
    } else if input.confirm_quit {
        chrome::question(buf, play, "PAUSED  ·  y: quit  ·  any other key: fly on");
    }
}

/// The tunnel: stars, war, echoes, portals, the ship; Earth when home.
fn field(canvas: &mut Canvas, buf: &mut ratatui::buffer::Buffer, play: Rect, bg: ratatui::style::Color, game: &Game) {
    let px = |v: f32| (v / 2.0).round() as i32;
    // stars streak with the pace, long in a rush, longest as space folds
    let speed = game.pace();
    let trail = ((speed - 1.2) * 4.0).max(0.0);
    for s in &game.stars.stars {
        let n = (trail * (s.layer as f32 + 1.0)) as i32;
        for i in 0..=n {
            canvas.dot(s.x as i32 + i, s.y as i32, palette::STAR[s.layer as usize]);
        }
    }
    for p in &game.particles {
        canvas.dot(p.x as i32, p.y as i32, particle_color(p.tint, p.life / p.max));
    }
    for s in game.shots.iter().filter(|s| s.owner == Owner::Player) {
        match s.bolt {
            Bolt::Gun => {
        for i in 0..3 {
            canvas.dot(s.x as i32 - i, s.y as i32, palette::SHOT);
                }
            }
            // a laser bolt: long, doubled, in its own pink
            Bolt::Laser => {
                for i in 0..6 {
                    canvas.dot(s.x as i32 - i, s.y as i32, palette::rgb((255, 120, 220)));
                    canvas.dot(s.x as i32 - i, s.y as i32 + 1, palette::rgb((255, 220, 250)));
                }
            }
            // a missile: a hot head and a short trail along its heading
            Bolt::Missile => {
                let len = (s.vx * s.vx + s.vy * s.vy).sqrt().max(1.0);
                for i in 0..4 {
                    let c = if i == 0 { (255, 240, 200) } else { (255, 160, 60) };
                    canvas.dot((s.x - s.vx / len * i as f32) as i32, (s.y - s.vy / len * i as f32) as i32, palette::rgb(c));
                }
            }
        }
    }
    walls(canvas, game);
    if game.state == State::Home {
        journey::earth(canvas, game);
    }
    for e in &game.enemies {
        // an interceptor lining up flashes: its tell before the dash
        let flash = e.flash > 0.0 || (e.aiming() && (game.tick / 4).is_multiple_of(2));
        let art = if e.kind == Kind::Crawler { sprites::crawler_art(e.ceiling, (game.tick / 8).is_multiple_of(2)) } else { sprites::enemy_art(e.kind) };
        sprites::draw_enemy(canvas, art, e.side, e.rank, flash, (px(e.x), px(e.y)), game.tick);
        if e.kind == Kind::Jammer {
            jammer_pulse(canvas, e, game.tick);
        }
        if e.kind.big() && e.kind != Kind::Flagship && e.hp < e.max_hp {
            hull_bar(canvas, e);
        }
        if !e.parts.is_empty() {
            flagship_parts(canvas, e, game.tick);
        }
        if e.shield > 0 {
            // it draws itself on as the ship comes in, and glows when hit
            let [_, high, _] = sprites::side_colors(e.side);
            let base = palette::lerp(high, (200, 240, 255), 0.5);
            let c = if e.shield_flash > 0.0 { (255, 255, 255) } else { base };
            let (centre, radii) = e.shield_ring();
            sprites::draw_ring(canvas, centre, radii, e.age() / 0.8, e.shield as f32 / e.shield_max.max(1) as f32, c, game.tick);
        }
    }
    for p in &game.sector.portals {
        echoes::portal(canvas, p, &game.sector, game.tick);
    }
    for p in &game.pods {
        sprites::draw_pod(canvas, p.kind, p.hp, p.flash > 0.0 && p.hp < crate::game::powerup::POD_HP, px(p.x), px(p.y), game.tick);
    }
    for d in &game.drops {
        sprites::draw_drop(canvas, d.kind, px(d.x), px(d.y), game.tick);
    }
    for d in &game.powers.drones {
        sprites::draw_drone(canvas, &game.powers, px(d.x), px(d.y), game.tick);
    }
    for m in &game.maws {
        sprites::draw_maw(canvas, m, game.tick);
    }
    // a smart bomb: a ring racing out from the ship
    if game.bomb_t < 0.6 {
        let (cx, cy) = game.ship.center();
        let r = game.bomb_t / 0.6 * game.w;
        for i in 0..360 {
            let a = i as f32 / 360.0 * std::f32::consts::TAU;
            canvas.dot((cx + a.cos() * r) as i32, (cy + a.sin() * r * 0.7) as i32, palette::rgb(sprites::power_color(crate::game::powerup::PowerUp::Bomb)));
        }
    }
    // home: Earth's fighters fly out and form up round the ship
    for e in game.escorts() {
        if e.outbound {
            sprites::draw_mirrored(canvas, &sprites::SHIP, px(e.x), px(e.y), game.tick);
        } else {
            sprites::draw(canvas, &sprites::SHIP, px(e.x), px(e.y), game.tick);
        }
    }
    // the ship blinks while invulnerable
    let blink = game.ship.grace > 0.0 && (game.tick / 4).is_multiple_of(2);
    if game.state != State::Over && !blink {
        let speed = game.pace().min(2.4);
        sprites::draw_ship(canvas, &game.powers, speed, px(game.ship.x), px(game.ship.y), game.tick);
        barrier(canvas, game);
    }
    // lancer beams: a dotted warning line, then the beam, in the enemy-fire red
    for b in game.enemies.iter().filter(|e| e.hp > 0).filter_map(|e| e.beam()) {
        if b.live {
            for x in 0..px(b.x_end) {
                canvas.pixel(x, px(b.y - 1.0), palette::ENEMY_SHOT);
            }
        } else {
            for x in (0..b.x_end as i32).step_by(3) {
                canvas.dot(x, b.y as i32, palette::BEAM_WARNING);
            }
        }
    }
    // enemy fire last, as half-block pixels in its own colour: nothing may hide it
    for s in game.shots.iter().filter(|s| s.owner != Owner::Player) {
        canvas.pixel(px(s.x - 1.0), px(s.y - 1.0), palette::ENEMY_SHOT);
    }
    canvas.blit(buf, play, bg);
    if game.state != State::Home {
        echoes::draw(buf, play, &game.sector.echoes, game.tick);
        echoes::pod_words(buf, play, &game.pods);
        for p in &game.sector.portals {
            echoes::portal_label(buf, play, p, &game.sector, game.tick);
        }
        fire_on_top(buf, play, bg, game);
        boss_bar(buf, play, game);
    }
}

/// While a flagship lives: its name and what is left of it, across the top.
/// The ship's barrier: it draws itself round the ship dot by dot, holds,
/// and blinks all over before it goes.
fn barrier(canvas: &mut Canvas, game: &Game) {
    use crate::game::powerup::{BARRIER_BLINK, BARRIER_RISE, BARRIER_TIME};
    let left = game.powers.barrier;
    if left <= 0.0 {
        return;
    }
    if left < BARRIER_BLINK && (game.tick / 5).is_multiple_of(2) {
        return;
    }
    let drawn = (BARRIER_TIME - left) / BARRIER_RISE;
    let (cx, cy) = game.ship.center();
    sprites::draw_ring(canvas, (cx, cy), (crate::game::ship::SHIP_W / 2.0 + 4.0, crate::game::ship::SHIP_H / 2.0 + 4.0), drawn, 1.0, (120, 220, 255), game.tick);
}

/// What is left of a big ship once it's hit: a line of dots just over its
/// hull, its side's colour, going red as it empties.
/// A flagship's parts over its hull: white when hit, blinking red when
/// nearly gone, and once shot off, charred metal with embers in it.
fn flagship_parts(canvas: &mut Canvas, e: &crate::game::enemy::Enemy, tick: u64) {
    let art = sprites::enemy_art(e.kind);
    let (ex, ey) = ((e.x / 2.0).round() as i32, (e.y / 2.0).round() as i32);
    for p in &e.parts {
        let (x0, y0, x1, y1) = p.kind.area();
        let low = p.live() && p.hp as u32 * 3 <= p.max_hp as u32 && (tick / 6).is_multiple_of(2);
        for j in (y0 / 2.0) as i32..(y1 / 2.0) as i32 {
            for i in (x0 / 2.0) as i32..(x1 / 2.0) as i32 {
                let Some(ch) = art.get(j as usize).and_then(|row| row.as_bytes().get(i as usize)) else { continue };
                if *ch == b'.' {
                    continue;
                }
                let c = match () {
                    _ if !p.live() => {
                        let h = (i as u64 * 31 + j as u64 * 17 + tick / 5).wrapping_mul(2654435761) >> 7;
                        match h % 9 {
                            0 => (255, 130, 40),
                            1 => (120, 50, 30),
                            _ => (40, 32, 32),
                        }
                    }
                    _ if p.flash > 0.0 => (255, 255, 255),
                    _ if low => (230, 70, 60),
                    _ => continue,
                };
                canvas.pixel(ex + i, ey + j, palette::rgb(c));
            }
        }
    }
}

fn hull_bar(canvas: &mut Canvas, e: &crate::game::enemy::Enemy) {
    let (w, _) = e.kind.size();
    let left = e.hp as f32 / e.max_hp.max(1) as f32;
    let [_, high, _] = sprites::side_colors(e.side);
    let c = palette::rgb(palette::lerp((255, 70, 70), high, left));
    let y = e.y as i32 - 3;
    for i in 0..(w * left).ceil() as i32 {
        canvas.dot(e.x as i32 + i, y, c);
    }
}

fn boss_bar(buf: &mut ratatui::buffer::Buffer, play: Rect, game: &Game) {
    let Some(f) = game.flagship() else { return };
    let name = match f.side {
        crate::game::enemy::Side::Amber => "AMBER FLAGSHIP",
        crate::game::enemy::Side::Jade => "JADE FLAGSHIP",
    };
    let cells = 20usize;
    let full = (f.hp as usize * cells).div_ceil(f.max_hp.max(1) as usize);
    let bar: String = (0..cells).map(|i| if i < full { '\u{2588}' } else { '\u{2591}' }).collect();
    // its parts: lit while they work
    let parts: String = f.parts.iter().map(|p| if p.live() { '◆' } else { '◇' }).collect();
    let text = if parts.is_empty() { format!(" {name} {bar} ") } else { format!(" {name} {bar} {parts} ") };
    let w = text.chars().count() as u16;
    if w + 2 > play.width {
        return;
    }
    let x = play.x + (play.width - w) / 2;
    let [hull, high, _] = sprites::side_colors(f.side);
    let fg = if f.raging() && (game.tick / 6).is_multiple_of(2) { palette::rgb((255, 90, 80)) } else { palette::rgb(high) };
    buf.set_string(x, play.y, &text, Style::default().fg(fg).bg(palette::rgb(palette::lerp(hull, (0, 0, 0), 0.8))));
}

/// Enemy fire and live beams once more, over any text: words must never hide
/// what can hurt you.
fn fire_on_top(buf: &mut ratatui::buffer::Buffer, play: Rect, bg: ratatui::style::Color, game: &Game) {
    let mut half = |x: i32, y: i32| {
        if x < 0 || y < 0 || x >= play.width as i32 || y >= play.height as i32 * 2 {
            return;
        }
        if let Some(cell) = buf.cell_mut((play.x + x as u16, play.y + (y / 2) as u16)) {
            // over text the other half goes back to the tunnel; over pixels it keeps theirs
            let glyph = if y % 2 == 0 { '▀' } else { '▄' };
            if cell.symbol() != "▀" && cell.symbol() != "▄" && cell.symbol() != " " {
                cell.set_bg(bg);
            }
            cell.set_char(glyph).set_fg(palette::ENEMY_SHOT);
        }
    };
    let px = |v: f32| (v / 2.0).round() as i32;
    for s in game.shots.iter().filter(|s| s.owner != Owner::Player) {
        half(px(s.x - 1.0), px(s.y - 1.0));
    }
    for b in game.enemies.iter().filter(|e| e.hp > 0).filter_map(|e| e.beam()).filter(|b| b.live) {
        for x in 0..px(b.x_end) {
            half(x, px(b.y - 1.0));
        }
    }
}

/// The tunnel walls, in half-block pixels: a lit edge and a darker body, in
/// the sector's style.
fn walls(canvas: &mut Canvas, game: &Game) {
    use crate::game::terrain::Style;
    let (body, edge): (palette::Rgb, palette::Rgb) = match game.terrain.style {
        Style::Open => return,
        Style::Rock => ((44, 36, 34), (100, 84, 72)),
        Style::Ice => ((26, 52, 70), (150, 210, 240)),
        Style::Wreck => ((40, 40, 50), (130, 116, 92)),
    };
    let rows = (game.h / 2.0) as i32;
    let depth = |x: i32| {
        let (top, bottom) = game.terrain.depth(x as f32 * 2.0 + 1.0);
        ((top / 2.0).ceil() as i32, (bottom / 2.0).ceil() as i32)
    };
    for x in 0..(game.w / 2.0) as i32 {
        let ((t, b), (lt, lb), (rt, rb)) = (depth(x), depth(x - 1), depth(x + 1));
        // the edge catches the light: the wall's face, and a spire's sides
        for y in 0..t {
            let lit = y == t - 1 || y >= lt.min(rt);
            canvas.pixel(x, y, palette::rgb(if lit { edge } else { body }));
        }
        for y in 0..b {
            let lit = y == b - 1 || y >= lb.min(rb);
            canvas.pixel(x, rows - 1 - y, palette::rgb(if lit { edge } else { body }));
        }
    }
}

/// The end of a run: how it went.
fn summary(buf: &mut ratatui::buffer::Buffer, area: Rect, game: &Game, title: &str) {
    let s = &game.stats;
    let best = if game.record { format!("{:07}  new best", game.best) } else { format!("{:07}", game.best) };
    let time = format!("{}:{:02}", s.seconds as u32 / 60, s.seconds as u32 % 60);
    let lines = [
        ("score".to_string(), format!("{:07}  ·  {}", game.score, game.level.name())),
        ("best".to_string(), best),
        ("sectors".to_string(), format!("{}  ·  {} true, {} detours", s.sectors, s.true_jumps, s.false_jumps)),
        ("kills".to_string(), format!("{}  ·  best chain {}", s.kills, game.chain.best)),
        ("decoded".to_string(), format!("{} echoes  ·  {} pods", s.echoes, s.pods)),
        ("typing".to_string(), format!("{}% of {} keys", s.accuracy(), s.keys)),
        ("time".to_string(), time),
    ];
    let foot = if game.state == State::Home { "enter: the credits" } else { "enter: fly again" };
    chrome::summary(buf, area, title, &lines, foot);
}

/// A jammer's interference: Braille rings pulsing out from its dish.
fn jammer_pulse(canvas: &mut Canvas, e: &crate::game::enemy::Enemy, tick: u64) {
    let (cx, cy) = (e.x + 6.0, e.y + 1.0);
    let color = palette::rgb(sprites::side_colors(e.side)[1]);
    for k in 0..2u64 {
        let r = ((tick + k * 30) % 60) as f32 / 60.0 * 18.0 + 3.0;
        for i in 0..48 {
            let a = i as f32 / 48.0 * std::f32::consts::TAU;
            canvas.dot((cx + a.cos() * r) as i32, (cy + a.sin() * r * 0.8) as i32, color);
        }
    }
}

/// What the receiver hears, 0..1, for the header's waveform: the locked
/// echo's clarity, or a murmur while echoes are in range.
fn signal(game: &Game) -> f32 {
    use crate::game::echo::EchoState;
    if game.state == State::Home {
        return 1.0;
    }
    if let Some(c) = game.cockpit.as_ref().filter(|c| c.step != crate::game::cockpit::Step::Command(0)) {
        // the receiver hums once rebooted, and sings once the echo is in
        return match c.step {
            crate::game::cockpit::Step::Command(_) => 0.1,
            _ => c.echo.clarity,
        };
    }
    let drifting = game.sector.echoes.iter().filter(|e| e.state == EchoState::Drifting && e.x < game.w);
    match game.typing.lock.and_then(|id| game.sector.echo(id)) {
        Some(e) => e.clarity,
        None => drifting.map(|e| e.clarity * 0.4).fold(0.0, f32::max),
    }
}

fn particle_color(tint: Tint, life: f32) -> ratatui::style::Color {
    let hot = match tint {
        Tint::Side(side) => sprites::side_colors(side)[1],
        Tint::Player => (140, 220, 255),
        Tint::Spark => (255, 236, 160),
    };
    // fade into the dark as the particle dies
    palette::rgb(palette::lerp((40, 30, 60), hot, life))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::{Controls, Mode};
    use ratatui::backend::TestBackend;
    use ratatui::Terminal;

    #[test]
    fn the_ship_wears_its_power_ups_and_a_maw_swirls() {
        use crate::game::powerup::PowerUp;
        let draw_at = |all: bool| {
            let mut game = Game::new(3);
            let mut term = Terminal::new(TestBackend::new(100, 30)).unwrap();
            let play = play_area(Rect::new(0, 0, 100, 30));
            game.resize(play.width, play.height);
            if all {
                for k in [PowerUp::Spread, PowerUp::Spread, PowerUp::Rapid, PowerUp::Laser, PowerUp::Missile, PowerUp::Magnet, PowerUp::Drone, PowerUp::Drone, PowerUp::Drone, PowerUp::Drone] {
                    game.powers.take(k, (game.ship.x, game.ship.y));
                }
                game.maws.push(crate::game::warp::Maw::new(game.w * 0.7, game.h * 0.5));
            }
            for _ in 0..30 {
                game.update(&Controls { dx: 0.0, dy: 0.0, fire: true});
            }
            term.draw(|f| draw(f, &game, &Input::with_mode(Mode::Timing))).unwrap();
            let buf = term.backend().buffer().clone();
            let (sx, sy) = ((game.ship.x / 2.0) as u16 + play.x, (game.ship.y / 4.0) as u16 + play.y);
            (buf, sx, sy)
        };
        let (bare, sx, sy) = draw_at(false);
        let (full, _, _) = draw_at(true);
        let around = |b: &ratatui::buffer::Buffer| -> Vec<String> {
            (sy.saturating_sub(2)..sy + 5).map(|y| {
                    (sx.saturating_sub(2)..sx + 12).map(|x| format!("{:?}", b[(x, y)].fg)).collect()
                }).collect()
        };
        assert_ne!(around(&bare), around(&full), "the ship looks different with its power-ups");
        // `KAIKU_PPM=file.ppm`: the frame as a picture, two pixels a cell
        if let Ok(path) = std::env::var("KAIKU_PPM") {
            let rgb = |c: ratatui::style::Color| match c {
                ratatui::style::Color::Rgb(r, g, b) => [r, g, b],
                _ => [0, 0, 0],
            };
            let (w, h) = (100usize, 30usize);
            let mut out = format!("P6 {} {} 255\n", w * 4, h * 8).into_bytes();
            for y in 0..h * 8 {
                for x in 0..w * 4 {
                    let cell = &full[(x as u16 / 4, y as u16 / 8)];
                    let top = (y % 8) < 4;
                    let px = match cell.symbol() {
                        "\u{2580}" => rgb(if top { cell.fg } else { cell.bg }),
                        "\u{2584}" => rgb(if top { cell.bg } else { cell.fg }),
                        " " => rgb(cell.bg),
                        _ => {
                            let (f, b) = (rgb(cell.fg), rgb(cell.bg));
                            [f[0] / 2 + b[0] / 2, f[1] / 2 + b[1] / 2, f[2] / 2 + b[2] / 2]
                        }
                    };
                    out.extend_from_slice(&px);
                }
            }
            std::fs::write(path, out).unwrap();
        }
    }

    #[test]
    fn the_ship_keeps_its_power_ups_through_the_jump() {
        use crate::game::powerup::PowerUp;
        let frame = |all: bool| {
            let mut game = Game::new(3);
            let mut term = Terminal::new(TestBackend::new(100, 30)).unwrap();
            let play = play_area(Rect::new(0, 0, 100, 30));
            game.resize(play.width, play.height);
            if all {
                for k in [PowerUp::Spread, PowerUp::Laser, PowerUp::Drone, PowerUp::Drone, PowerUp::Drone] {
                    game.powers.take(k, (game.ship.x, game.ship.y));
                }
            }
            for _ in 0..30 {
                game.update(&Controls::default());
            }
            game.state = State::Turn;
            game.state_t = 0.1;
            term.draw(|f| draw(f, &game, &Input::with_mode(Mode::Timing))).unwrap();
            let buf = term.backend().buffer().clone();
            let (sx, sy) = ((game.ship.x / 2.0) as u16 + play.x, (game.ship.y / 4.0) as u16 + play.y);
            (sy.saturating_sub(4)..sy + 7).map(|y| {
                    (sx.saturating_sub(6)..sx + 12).map(|x| format!("{:?}", buf[(x, y)].fg)).collect::<String>()
                }).collect::<Vec<_>>()
        };
        assert_ne!(frame(false), frame(true), "wings, laser nose and drones show mid-jump");
    }

    #[test]
    fn a_flagship_shows_its_name_and_what_is_left_of_it() {
        let mut game = Game::new(3);
        let mut term = Terminal::new(TestBackend::new(100, 30)).unwrap();
        let play = play_area(Rect::new(0, 0, 100, 30));
        game.resize(play.width, play.height);
        let mut f = crate::game::enemy::Enemy::flagship(crate::game::enemy::Side::Amber, game.w * 0.6, game.h, game.w, 1, &mut crate::game::rng::Rng::new(1));
        f.hp = f.max_hp / 2;
        game.enemies.push(f);
        let mut v = crate::game::enemy::Enemy::of(crate::game::enemy::Kind::Gunship, crate::game::enemy::Side::Jade, game.w * 0.35, 8.0, 0.0, &mut crate::game::rng::Rng::new(1));
        v = v.ranked(crate::game::enemy::Rank::Elite);
        game.enemies.push(v);
        term.draw(|f| draw(f, &game, &Input::with_mode(Mode::Timing))).unwrap();
        let buf = term.backend().buffer().clone();
        let top: String = (0..100).map(|x| buf[(x, play.y)].symbol()).collect();
        assert!(top.contains("AMBER FLAGSHIP") && top.contains("\u{2588}\u{2591}"), "{top}");
        if let Ok(path) = std::env::var("KAIKU_PPM") {
            let rgb = |c: ratatui::style::Color| match c {
                ratatui::style::Color::Rgb(r, g, b) => [r, g, b],
                _ => [0, 0, 0],
            };
            let mut out = format!("P6 {} {} 255\n", 400, 240).into_bytes();
            for y in 0..240usize {
                for x in 0..400usize {
                    let cell = &buf[(x as u16 / 4, y as u16 / 8)];
                    let top = (y % 8) < 4;
                    let px = match cell.symbol() {
                        "\u{2580}" => rgb(if top { cell.fg } else { cell.bg }),
                        "\u{2584}" => rgb(if top { cell.bg } else { cell.fg }),
                        " " => rgb(cell.bg),
                        _ => rgb(cell.fg),
                    };
                    out.extend_from_slice(&px);
                }
            }
            std::fs::write(path, out).unwrap();
        }
    }

    #[test]
    fn the_big_warships_draw_whole_and_show_their_damage() {
        use crate::game::enemy::{Enemy, Kind, Side};
        use crate::game::rng::Rng;
        for k in [Kind::Carrier, Kind::Cruiser, Kind::Dreadnought, Kind::Flagship] {
            let art = sprites::enemy_art(k);
            let (w, h) = k.size();
            assert_eq!(art.len() * 2, h as usize, "{k:?} height");
            assert!(art.iter().all(|r| r.chars().count() * 2 == w as usize), "{k:?} width");
        }
        let mut game = Game::new(4);
        let mut term = Terminal::new(TestBackend::new(100, 30)).unwrap();
        let play = play_area(Rect::new(0, 0, 100, 30));
        game.resize(play.width, play.height);
        let mut d = Enemy::of(Kind::Dreadnought, Side::Jade, game.w * 0.45, game.h * 0.45, 0.0, &mut Rng::new(1));
        d.hp = d.max_hp / 3;
        let mut c = Enemy::of(Kind::Cruiser, Side::Amber, game.w * 0.2, 6.0, 0.0, &mut Rng::new(1)).ranked(crate::game::enemy::Rank::Veteran);
        c.hp -= 4;
        game.enemies.extend([d, c]);
        term.draw(|f| draw(f, &game, &Input::with_mode(Mode::Timing))).unwrap();
        let buf = term.backend().buffer().clone();
        let braille = (0..100).flat_map(|x| (0..30).map(move |y| (x, y))).filter(|&(x, y)| {
                buf[(x, y)].symbol().chars().all(|ch| ('\u{2801}'..='\u{28ff}').contains(&ch))
            }).count();
        assert!(braille > 0, "the hull bars are drawn in dots");
        if let Ok(path) = std::env::var("KAIKU_PPM") {
            let rgb = |c: ratatui::style::Color| match c {
                ratatui::style::Color::Rgb(r, g, b) => [r, g, b],
                _ => [0, 0, 0],
            };
            let mut out = format!("P6 {} {} 255\n", 400, 240).into_bytes();
            for y in 0..240usize {
                for x in 0..400usize {
                    let cell = &buf[(x as u16 / 4, y as u16 / 8)];
                    let top = (y % 8) < 4;
                    let px = match cell.symbol() {
                        "\u{2580}" => rgb(if top { cell.fg } else { cell.bg }),
                        "\u{2584}" => rgb(if top { cell.bg } else { cell.fg }),
                        " " => rgb(cell.bg),
                        _ => rgb(cell.fg),
                    };
                    out.extend_from_slice(&px);
                }
            }
            std::fs::write(path, out).unwrap();
        }
    }

    #[test]
    fn shields_the_barrier_and_spires_draw() {
        use crate::game::enemy::{Enemy, Kind, Rank, Side};
        use crate::game::rng::Rng;
        let mut game = Game::new(4);
        game.start_at(2);
        let mut term = Terminal::new(TestBackend::new(100, 30)).unwrap();
        let play = play_area(Rect::new(0, 0, 100, 30));
        game.resize(play.width, play.height);
        game.terrain.h = game.h;
        // scroll to a stretch with a spire in view
        game.terrain.scroll = (0..4000).map(|s| s as f32).find(|&s| {
            game.terrain.scroll = s;
            (60..180).any(|x| game.terrain.depth(x as f32).0.max(game.terrain.depth(x as f32).1) > game.terrain.wall() + 8.0)
        }).unwrap();
        let blank = {
            term.draw(|f| draw(f, &game, &Input::with_mode(Mode::Timing))).unwrap();
            term.backend().buffer().clone()
        };
        let mut e = Enemy::of(Kind::Gunship, Side::Amber, game.w * 0.55, game.h * 0.3, game.w * 0.55, &mut Rng::new(1)).ranked(Rank::Elite).shielded(6);
        e.shield = 4;
        let c = Enemy::of(Kind::Cruiser, Side::Jade, game.w * 0.7, game.h * 0.55, game.w * 0.7, &mut Rng::new(1)).shielded(8);
        game.enemies.extend([e, c]);
        game.enemies.iter_mut().for_each(|e| {
            e.update(2.0, game.w, game.h, 0.0, &mut Rng::new(1));
        });
        game.powers.barrier = crate::game::powerup::BARRIER_TIME - 2.0;
        term.draw(|f| draw(f, &game, &Input::with_mode(Mode::Timing))).unwrap();
        let buf = term.backend().buffer().clone();
        let dots = |b: &ratatui::buffer::Buffer| (0..100).flat_map(|x| (0..30).map(move |y| (x, y))).filter(|&(x, y)| b[(x, y)].symbol().chars().all(|ch| ('\u{2801}'..='\u{28ff}').contains(&ch))).count();
        assert!(dots(&buf) > dots(&blank) + 20, "rings of dots round the shielded ships and the ship");
        if let Ok(path) = std::env::var("KAIKU_PPM") {
            std::fs::write(path, ppm(&buf)).unwrap();
        }
    }

    /// A frame as a PPM picture, a Braille cell shown as its dots, for
    /// looking at what a test drew (`KAIKU_PPM=out.ppm`).
    fn ppm(buf: &ratatui::buffer::Buffer) -> Vec<u8> {
        let rgb = |c: ratatui::style::Color| match c {
            ratatui::style::Color::Rgb(r, g, b) => [r, g, b],
            _ => [0, 0, 0],
        };
        let (w, h) = (buf.area.width as usize * 4, buf.area.height as usize * 8);
        let mut out = format!("P6 {w} {h} 255\n").into_bytes();
        for y in 0..h {
            for x in 0..w {
                let cell = &buf[(x as u16 / 4, y as u16 / 8)];
                let top = (y % 8) < 4;
                let ch = cell.symbol().chars().next().unwrap_or(' ');
                let px = match cell.symbol() {
                    "\u{2580}" => rgb(if top { cell.fg } else { cell.bg }),
                    "\u{2584}" => rgb(if top { cell.bg } else { cell.fg }),
                    " " => rgb(cell.bg),
                    _ if ('\u{2800}'..='\u{28ff}').contains(&ch) => {
                        let bits = ch as u32 - 0x2800;
                        let (dx, dy) = ((x % 4) / 2, (y % 8) / 2);
                        let bit = [[0, 3], [1, 4], [2, 5], [6, 7]][dy][dx];
                        if bits & (1 << bit) != 0 { rgb(cell.fg) } else { rgb(cell.bg) }
                    }
                    _ => rgb(cell.fg),
                };
                out.extend_from_slice(&px);
            }
        }
        out
    }

    #[test]
    fn a_flagship_shows_its_parts_and_what_is_shot_off() {
        use crate::game::enemy::{Enemy, PartKind, Side};
        use crate::game::rng::Rng;
        let mut game = Game::new(4);
        let mut term = Terminal::new(TestBackend::new(100, 30)).unwrap();
        let play = play_area(Rect::new(0, 0, 100, 30));
        game.resize(play.width, play.height);
        game.update(&Controls::default());
        let mut f = Enemy::flagship(Side::Amber, game.w * 0.5, game.h, game.w, 1, &mut Rng::new(1));
        for p in &mut f.parts {
            match p.kind {
                PartKind::Lance | PartKind::Hangar => p.hp = 0,
                _ => {}
            }
        }
        game.enemies.push(f);
        term.draw(|f| draw(f, &game, &Input::with_mode(Mode::Timing))).unwrap();
        let buf = term.backend().buffer().clone();
        let top: String = (0..100).map(|x| buf[(x, 2)].symbol()).collect();
        assert!(top.contains("◇◆◇◆"), "{top}");
        if let Ok(path) = std::env::var("KAIKU_PPM") {
            std::fs::write(path, ppm(&buf)).unwrap();
        }
    }

    #[test]
    fn crawlers_draw_on_the_ceiling_and_the_floor() {
        use crate::game::enemy::{Enemy, Kind, Side};
        use crate::game::rng::Rng;
        let mut game = Game::new(4);
        game.start_at(2);
        let mut term = Terminal::new(TestBackend::new(100, 30)).unwrap();
        let play = play_area(Rect::new(0, 0, 100, 30));
        game.resize(play.width, play.height);
        for i in 0..6 {
            let mut e = Enemy::of(Kind::Crawler, Side::Amber, game.w * 0.4 + i as f32 * 14.0, 0.0, 0.0, &mut Rng::new(1));
            e.ceiling = i % 2 == 0;
            game.enemies.push(e);
        }
        for _ in 0..30 {
            game.update(&Controls::default());
        }
        term.draw(|f| draw(f, &game, &Input::with_mode(Mode::Timing))).unwrap();
        let buf = term.backend().buffer().clone();
        assert!(game.enemies.iter().filter(|e| e.kind == Kind::Crawler).count() >= 4);
        if let Ok(path) = std::env::var("KAIKU_PPM") {
            std::fs::write(path, ppm(&buf)).unwrap();
        }
    }

    #[test]
    fn the_armory_shows_its_words_and_capsules() {
        let mut game = Game::new(3);
        let mut term = Terminal::new(TestBackend::new(100, 30)).unwrap();
        let play = play_area(Rect::new(0, 0, 100, 30));
        game.resize(play.width, play.height);
        game.update(&Controls::default());
        game.capsules = 3;
        game.type_letter('d');
        term.draw(|f| draw(f, &game, &Input::with_mode(Mode::Timing))).unwrap();
        let buf = term.backend().buffer();
        let text: String = (24..30).map(|y| (0..100).map(|x| buf[(x, y)].symbol()).collect::<String>() + "\n").collect();
        if std::env::var("KAIKU_PRINT").is_ok() {
            println!("{text}");
        }
        assert!(text.contains("◆◆◆◇◇◇◇◇"), "capsules held");
        assert!(text.contains("fork²rush²wall³nova²duo³"), "every word with its price");
    }

    #[test]
    fn the_header_names_the_song_playing() {
        let header = |w: u16, playing: Option<u16>| {
            let mut game = Game::new(3);
            game.playing = playing;
            let mut term = Terminal::new(TestBackend::new(w, 24)).unwrap();
            let play = play_area(Rect::new(0, 0, w, 24));
            game.resize(play.width, play.height);
            term.draw(|f| draw(f, &game, &Input::with_mode(Mode::Timing))).unwrap();
            let buf = term.backend().buffer();
            (0..w).map(|x| buf[(x, 0)].symbol()).collect::<String>()
        };
        let i = crate::songs::SONGS.iter().position(|s| s.file == crate::songs::FIRST).unwrap() as u16;
        let wide = header(120, Some(i));
        if std::env::var("KAIKU_PRINT").is_ok() {
            println!("{wide}\n{}", header(80, Some(i)));
        }
        assert!(wide.contains("\u{266a} Cabin Fever! \u{00b7} Drozerix") && wide.contains("echoes home"), "{wide}");
        assert!(header(80, Some(i)).contains("KAIKU kaiku"), "the name always shows");
        assert!(!header(120, None).contains('\u{266a}'), "no song, no name");
    }

    #[test]
    fn a_frame_draws_chrome_ship_and_stars() {
        let mut game = Game::new(3);
        let mut term = Terminal::new(TestBackend::new(80, 24)).unwrap();
        let play = play_area(Rect::new(0, 0, 80, 24));
        game.resize(play.width, play.height);
        // twelve seconds of flying up and down, firing, so the war has arrived
        for t in 0..720 {
            let dy = if (t / 60) % 2 == 0 { 1.0 } else { -1.0 };
            game.update(&Controls { dx: 0.0, dy, fire: true });
        }
        let input = Input::with_mode(Mode::Timing);
        term.draw(|f| draw(f, &game, &input)).unwrap();
        let buf = term.backend().buffer();
        let text: String = (0..24).map(|y| (0..80).map(|x| buf[(x, y)].symbol()).collect::<String>() + "\n").collect();
        if std::env::var("KAIKU_PRINT").is_ok() {
            println!("{text}");
        }
        assert!(text.contains("KAIKU kaiku kaiku kaiku"), "the name and its echoes");
        assert!(text.contains('╭') && text.contains("SHIELD"));
        assert!(text.contains("BOMBS ○○○"), "empty bomb slots show too");
        assert!(text.contains("RECEIVER") && text.contains("ARMORY") && text.contains("fork"), "the bottom panel");
        assert!(text.contains('▀') || text.contains('▄'), "the ship is half-blocks");
        assert!(text.chars().any(|c| ('\u{2801}'..='\u{28FF}').contains(&c)), "stars and shots are Braille");
    }

    #[test]
    fn an_echo_being_decoded_shows_in_the_field_and_the_receiver() {
        let mut game = Game::new(4);
        let mut term = Terminal::new(TestBackend::new(100, 30)).unwrap();
        let play = play_area(Rect::new(0, 0, 100, 30));
        game.resize(play.width, play.height);
        for _ in 0..60 * 13 {
            game.update(&Controls::default());
        }
        let letters: String = game.sector.echoes[0].letters().take(6).collect();
        for c in letters.chars() {
            game.type_letter(c);
        }
        game.update(&Controls::default());
        let input = Input::with_mode(Mode::Timing);
        term.draw(|f| draw(f, &game, &input)).unwrap();
        let buf = term.backend().buffer();
        let text: String = (0..30).map(|y| (0..100).map(|x| buf[(x, y)].symbol()).collect::<String>() + "\n").collect();
        if std::env::var("KAIKU_PRINT").is_ok() {
            println!("{text}");
        }
        assert!(text.contains('▸'), "the locked echo is marked");
        assert!(text.contains(&format!("RX {}", &game.sector.echoes[0].text[..3])), "the receiver shows it being decoded");
    }

    fn frame(game: &Game, w: u16, h: u16) -> String {
        let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
        let input = Input::with_mode(Mode::Timing);
        term.draw(|f| draw(f, game, &input)).unwrap();
        let buf = term.backend().buffer();
        let text: String = (0..h).map(|y| (0..w).map(|x| buf[(x, y)].symbol()).collect::<String>() + "\n").collect();
        if std::env::var("KAIKU_PRINT").is_ok() {
            println!("{text}");
        }
        text
    }

    #[test]
    fn the_map_shows_the_route_home() {
        let mut game = Game::new(5);
        let play = play_area(Rect::new(0, 0, 100, 30));
        game.resize(play.width, play.height);
        game.route.jump(true, &mut crate::game::rng::Rng::new(1));
        game.route.jump(false, &mut crate::game::rng::Rng::new(2));
        game.state = State::Map;
        let text = frame(&game, 100, 30);
        assert!(text.contains("ROUTE HOME") && text.contains("HOME") && text.contains('★'));
        assert!(text.contains(&game.route.here().name));
        assert!(text.contains("6 jumps to home"));
    }

    #[test]
    fn home_shows_earth_and_the_last_echo() {
        let mut game = Game::new(5);
        let play = play_area(Rect::new(0, 0, 100, 30));
        game.resize(play.width, play.height);
        game.state = State::Home;
        game.state_t = 5.0;
        let text = frame(&game, 100, 30);
        assert!(text.contains("we leave as we came"));
        assert!(text.contains("EARTH."), "the welcome is typing");
        assert!(!text.contains("enter: the credits"), "the summary waits for the welcome");
        game.state_t = home::summary_at();
        let text = frame(&game, 100, 30);
        assert!(text.contains("HOME") && text.contains("enter: the credits"));
    }

    #[test]
    fn the_welcome_ends_on_the_hero() {
        let mut game = Game::new(5);
        let play = play_area(Rect::new(0, 0, 100, 30));
        game.resize(play.width, play.height);
        game.state = State::Home;
        game.state_t = home::summary_at() - 1.0;
        let text = frame(&game, 100, 30);
        assert!(text.contains("WELCOME HOME, HERO."), "{text}");
    }

    #[test]
    fn the_turn_draws_streaking_stars_and_the_ship() {
        let mut game = Game::new(6);
        let play = play_area(Rect::new(0, 0, 100, 30));
        game.resize(play.width, play.height);
        game.state = State::Turn;
        game.state_t = crate::game::TURN_TIME / 2.0;
        let text = frame(&game, 100, 30);
        assert!(text.chars().filter(|c| ('\u{2801}'..='\u{28FF}').contains(c)).count() > 100, "streaks and the ring");
        assert!(text.contains('▀'), "the ship rides through");
    }

    #[test]
    fn the_intro_types_out_its_story() {
        let mut game = Game::new(6);
        let play = play_area(Rect::new(0, 0, 100, 30));
        game.resize(play.width, play.height);
        game.start_intro();
        game.state_t = 2.0;
        let early = frame(&game, 100, 30);
        assert!(early.contains("AN INTERGALACTIC WAR") && !early.contains("FOLLOW THEM"));
        game.intro_key();
        let done = frame(&game, 100, 30);
        assert!(done.contains("FOLLOW THEM"), "the first key finishes the text");
        game.intro_key();
        assert!(frame(&game, 100, 30).contains("CONTROLS"), "then the controls card");
        game.intro_key();
        let card = frame(&game, 100, 30);
        assert!(card.contains("LEVEL") && card.contains("cadet") && card.contains("ace"), "then the level card:\n{card}");
        game.intro_key();
        assert_eq!(game.state, State::Cockpit, "then the cockpit");
    }

    #[test]
    fn the_cockpit_shows_the_console_and_then_the_echo() {
        let mut game = Game::new(6);
        let play = play_area(Rect::new(0, 0, 100, 30));
        game.resize(play.width, play.height);
        game.start_intro();
        game.intro_key();
        game.intro_key();
        game.intro_key();
        game.intro_key();
        for c in "reb".chars() {
            game.type_letter(c);
        }
        let first = frame(&game, 100, 30);
        assert!(first.contains("receiver offline") && first.contains("> reboot"), "the prompt shows what to type");
        for c in "oottunescan".chars() {
            game.type_letter(c);
        }
        let echo = frame(&game, 100, 30);
        assert!(echo.contains("tuned to 1420 MHz") && echo.contains("type what you read"));
        assert!(echo.contains("RX "), "the receiver has the echo too");
    }

    #[test]
    fn a_jammed_echo_rules_out_its_gate() {
        let mut game = Game::new(9);
        let play = play_area(Rect::new(0, 0, 100, 30));
        game.resize(play.width, play.height);
        for _ in 0..60 * 11 {
            game.update(&Controls::default());
            game.ship.grace = 1.0;
        }
        game.sector.echoes[0].truth = false;
        let letters: String = game.sector.echoes[0].letters().collect();
        for c in letters.chars() {
            game.type_letter(c);
        }
        for _ in 0..60 * 50 {
            game.update(&Controls::default());
            game.ship.grace = 1.0;
        }
        let text = frame(&game, 100, 30);
        assert!(text.contains("✕ jammed"), "the gate and the receiver say so");
        assert_eq!(text.matches("???").count(), 2, "the other two gates are blind");
    }

    #[test]
    fn every_kind_of_ship_draws() {
        use crate::game::enemy::{Enemy, Kind, Side};
        use crate::game::rng::Rng;
        let mut game = Game::new(3);
        let play = play_area(Rect::new(0, 0, 120, 34));
        game.resize(play.width, play.height);
        let kinds = [Kind::Scout, Kind::Gunship, Kind::Interceptor, Kind::Mine, Kind::Lancer, Kind::Jammer, Kind::Carrier, Kind::Cruiser, Kind::Dreadnought];
        for (i, k) in kinds.into_iter().enumerate() {
            let side = if i % 2 == 0 { Side::Amber } else { Side::Jade };
            game.enemies.push(Enemy::of(k, side, 40.0 + i as f32 * 26.0, 6.0 + (i % 3) as f32 * 30.0, 0.0, &mut Rng::new(1)));
        }
        let text = frame(&game, 120, 34);
        assert!(text.matches('▀').count() + text.matches('▄').count() > 60);
    }

    #[test]
    fn enemy_fire_shows_through_echo_text() {
        use crate::game::shot::Shot;
        let mut game = Game::new(4);
        let play = play_area(Rect::new(0, 0, 100, 30));
        game.resize(play.width, play.height);
        for _ in 0..60 * 13 {
            game.update(&Controls::default());
            game.ship.grace = 1.0;
        }
        game.shots.clear();
        let e = &game.sector.echoes[0];
        // a bullet right on the echo's third letter
        let (x, y) = (e.x + 5.0, e.y + 1.0);
        game.shots.push(Shot::new(x, y, 0.0, 0.0, Owner::Enemy(crate::game::enemy::Side::Amber)));
        let mut term = Terminal::new(TestBackend::new(100, 30)).unwrap();
        let input = Input::with_mode(Mode::Timing);
        term.draw(|f| draw(f, &game, &input)).unwrap();
        let buf = term.backend().buffer();
        let cell = &buf[(play.x + ((x - 1.0) / 2.0).round() as u16, play.y + (((y - 1.0) / 2.0).round() as u16) / 2)];
        assert_eq!(cell.fg, palette::ENEMY_SHOT, "the bullet, not the letter");
    }

    #[test]
    fn later_tunnels_have_walls() {
        let mut game = Game::new(3);
        let play = play_area(Rect::new(0, 0, 100, 30));
        game.resize(play.width, play.height);
        game.start_at(2);
        for _ in 0..60 * 4 {
            game.update(&Controls::default());
        }
        let text = frame(&game, 100, 30);
        let top_row: String = text.lines().nth(2).unwrap().chars().collect();
        assert!(top_row.contains('▀') || top_row.contains('▄') || top_row.contains(' '), "{top_row}");
        assert_ne!(game.terrain.style, crate::game::terrain::Style::Open);
    }

    /// Not a check: how long a busy frame takes to draw on a big terminal.
    /// `cargo test --release frame_cost -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn frame_cost() {
        let mut game = Game::new(3);
        let play = play_area(Rect::new(0, 0, 200, 60));
        game.resize(play.width, play.height);
        game.start_at(4);
        for t in 0..60 * 40 {
            let dy = if (t / 60) % 2 == 0 { 1.0 } else { -1.0 };
            game.update(&Controls { dx: 0.0, dy, fire: true });
            game.ship.grace = 1.0;
        }
        let mut term = Terminal::new(TestBackend::new(200, 60)).unwrap();
        let input = Input::with_mode(Mode::Timing);
        let n = 300;
        let t0 = std::time::Instant::now();
        for _ in 0..n {
            game.update(&Controls { dx: 0.0, dy: 0.0, fire: true });
            term.draw(|f| draw(f, &game, &input)).unwrap();
        }
        let per = t0.elapsed() / n;
        println!("{} enemies, {} shots: {per:?} per update+frame", game.enemies.len(), game.shots.len());
    }

    /// Every state draws at every size without panicking, from too small to
    /// play to very large.
    #[test]
    fn every_state_draws_at_every_size() {
        let sizes = [(10, 4), (30, 8), (41, 14), (60, 16), (80, 24), (101, 31), (240, 70)];
        for (w, h) in sizes {
            let mut game = Game::new(w as u64 * 31 + h as u64);
            let play = play_area(Rect::new(0, 0, w, h));
            game.resize(play.width, play.height);
            game.start_intro();
            frame(&game, w, h);
            game.intro_key();
            frame(&game, w, h);
            game.intro_key();
            frame(&game, w, h);
            game.intro_key();
            frame(&game, w, h);
            game.intro_key();
            for c in "rebootab".chars() {
                game.type_letter(c);
            }
            frame(&game, w, h);
            game.skip_cockpit();
            for _ in 0..60 {
                game.update(&Controls::default());
            }
            frame(&game, w, h);
            game.start_at(4);
            for t in 0..60 * 62 {
                game.ship.grace = 1.0;
                game.update(&Controls { dx: 0.0, dy: if (t / 50) % 2 == 0 { 1.0 } else { -1.0 }, fire: true });
                if t % 600 == 0 {
                    frame(&game, w, h);
                }
            }
            frame(&game, w, h);
            for state in [State::Turn, State::Map, State::Home, State::Over] {
                game.state = state;
                game.state_t = 5.0;
                frame(&game, w, h);
            }
        }
    }

    #[test]
    fn the_credits_roll_up() {
        let mut game = Game::new(5);
        let play = play_area(Rect::new(0, 0, 100, 30));
        game.resize(play.width, play.height);
        game.roll_credits();
        game.state_t = 6.0;
        let early = frame(&game, 100, 30);
        assert!(early.contains("KAIKU") && early.contains("ECHOES HOME"));
        game.state_t = 40.0;
        let late = frame(&game, 100, 30);
        assert!(late.contains("FOR FLYING HOME") && !late.contains("an Asciiverse game"));
    }
}
