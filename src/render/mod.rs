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
        heat: game.ship.heat,
        overheated: game.ship.overheated,
        tick: game.tick,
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
    // jammers lurk under the rock: drawn before it, their rings after
    for e in game.enemies.iter().filter(|e| e.kind == Kind::Jammer) {
        sprites::draw_enemy(canvas, sprites::enemy_art(e.kind), e.side, e.rank, e.flash > 0.0, (px(e.x), px(e.y)), game.tick);
    }
    walls(canvas, game);
    if game.state == State::Home {
        journey::earth(canvas, game);
    }
    for e in &game.enemies {
        // an interceptor lining up flashes: its tell before the dash
        let flash = e.flash > 0.0 || (e.aiming() && (game.tick / 4).is_multiple_of(2));
        before_enemy(canvas, game, e);
        let (art, flip, (dx, dy)) = look(e, game.tick);
        // armor is steel, whoever's it is
        let rank = if e.kind.armored() { e.rank.max(crate::game::enemy::Rank::Veteran) } else { e.rank };
        if e.kind != Kind::Jammer {
            let at = (px(e.x) + dx, px(e.y) + dy);
            if flip {
                sprites::draw_enemy_flipped(canvas, art, e.side, rank, flash, at, game.tick);
            } else {
                sprites::draw_enemy(canvas, art, e.side, rank, flash, at, game.tick);
            }
        }
        after_enemy(canvas, e, game.tick);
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
    // ships sunk by their signals, going down in flames
    for w in &game.wrecks {
        let (art, _, (dx, dy)) = look(&w.ship, game.tick);
        let skew = (w.age * 0.9).min(0.8) * if w.vx < 0.0 { -1.0 } else { 1.0 };
        sprites::draw_charred(canvas, art, (px(w.ship.x) + dx, px(w.ship.y) + dy), skew, game.tick);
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
        // a hot gun glows at the muzzle, amber to red
        let heat = game.ship.heat;
        if heat > 0.4 {
            let (nx, ny) = game.ship.nose();
            let t = ((heat - 0.4) / 0.6).min(1.0);
            let glow = palette::lerp((255, 190, 60), (255, 50, 30), t);
            let flicker = game.ship.overheated && (game.tick / 3).is_multiple_of(2);
            for (dx, dy) in [(0, 0), (1, 0), (0, -1), (0, 1), (2, 0)].into_iter().take(1 + (t * 4.0) as usize) {
                if !flicker {
                    canvas.dot(nx as i32 + dx, ny as i32 + dy, palette::rgb(glow));
                }
            }
        }
        barrier(canvas, game);
    }
    // pylon pairs' force fields: a crackle, then a shimmering wall
    for (x, y0, y1, live) in game.fields() {
        force_field(canvas, x, y0, y1, live, game.tick);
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
    // a lander's missiles trail smoke
    for s in game.shots.iter().filter(|s| s.owner != Owner::Player && s.bolt == Bolt::Missile) {
        let len = (s.vx * s.vx + s.vy * s.vy).sqrt().max(1.0);
        for i in 2..9 {
            let c = palette::lerp((255, 170, 70), (90, 80, 90), i as f32 / 9.0);
            canvas.dot((s.x - s.vx / len * i as f32) as i32, (s.y - s.vy / len * i as f32) as i32, palette::rgb(c));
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
        echoes::signals(buf, play, game);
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
    // the rock's face catches the light, its rim brightest, darkening into
    // the body: a bevel that rounds the boulders and shelves
    let shade = |inside: i32| palette::rgb(match inside {
        0 => edge,
        1 => palette::lerp(body, edge, 0.45),
        2 => palette::lerp(body, edge, 0.2),
        _ => body,
    });
    let cols = (game.w / 2.0) as i32;
    let depths: Vec<(i32, i32)> = (-3..cols + 3).map(depth).collect();
    let at = |x: i32| depths[(x + 3) as usize];
    for x in 0..cols {
        let (t, b) = at(x);
        // how far a pixel is inside the rock: from the face below or above
        // it, and from the face beside it, a few columns either way
        for y in 0..t {
            let side = (1..=3).find(|&k| at(x - k).0 <= y || at(x + k).0 <= y).unwrap_or(4) - 1;
            canvas.pixel(x, y, shade((t - 1 - y).min(side)));
        }
        for y in 0..b {
            let side = (1..=3).find(|&k| at(x - k).1 <= y || at(x + k).1 <= y).unwrap_or(4) - 1;
            canvas.pixel(x, rows - 1 - y, shade((b - 1 - y).min(side)));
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

/// Which art an enemy wears now, whether upside down, and how far its art
/// sits from its corner, in pixels (a puffed puffer grows round its middle).
fn look(e: &crate::game::enemy::Enemy, tick: u64) -> (&'static [&'static str], bool, (i32, i32)) {
    match e.kind {
        Kind::Crawler => (sprites::crawler_art(e.ceiling, (tick / 8).is_multiple_of(2)), false, (0, 0)),
        Kind::Lander if e.landed() => (&sprites::LANDER_DOWN, e.ceiling, (0, 0)),
        Kind::Pylon => (&sprites::PYLON, e.ceiling, (0, 0)),
        Kind::Catcher => (&sprites::CATCHER, !e.ceiling, (0, 0)),
        Kind::Puffer if e.puff > 0.5 => (&sprites::PUFFER_BIG, false, (-2, -2)),
        Kind::Flail => (&sprites::FLAIL[(tick / 5 % 2) as usize], false, (0, 0)),
        Kind::Jelly => (&sprites::JELLY[usize::from(e.stroke() < 1.0)], false, (0, 0)),
        k => (sprites::enemy_art(k), false, (0, 0)),
    }
}

/// What goes behind an enemy: a jelly's tendrils, a darter's streak, a
/// flail's swing, a lander's thrust.
fn before_enemy(canvas: &mut Canvas, game: &Game, e: &crate::game::enemy::Enemy) {
    use std::f32::consts::TAU;
    let [hull, high, engine] = sprites::side_colors(e.side);
    let tick = game.tick as f32;
    match e.kind {
        Kind::Jelly => {
            // four tendrils trailing from the back of the bell, waving,
            // fading from its glow to nothing
            let (bx, by) = (e.x + 11.0, e.y + 5.0);
            let swim = if e.dashing() { 0.6 } else { 1.0 };
            for k in 0..4 {
                let off = (k as f32 - 1.5) * 2.2;
                let len = 16.0 + (k % 2) as f32 * 6.0;
                let mut i = 0.0;
                while i < len {
                    let wave = ((tick * 0.12 - i * 0.35 + k as f32 * 1.7).sin()) * (1.0 + i * 0.12) * swim;
                    let c = palette::lerp(palette::lerp(high, (255, 255, 255), 0.4), hull, i / len);
                    canvas.dot((bx + i) as i32, (by + off * (1.0 + i / 30.0) + wave) as i32, palette::rgb(c));
                    i += 1.0;
                }
            }
        }
        Kind::Darter if e.dashing() => {
            // a streak along the way it came
            let (cx, cy) = e.aabb().center();
            let len = (e.vel.0 * e.vel.0 + e.vel.1 * e.vel.1).sqrt().max(1.0);
            for i in 4..22 {
                let c = palette::lerp(high, hull, i as f32 / 22.0);
                canvas.dot((cx - e.vel.0 / len * i as f32) as i32, (cy - e.vel.1 / len * i as f32 + (i % 3) as f32 - 1.0) as i32, palette::rgb(c));
            }
        }
        Kind::Flail => {
            for (k, (x, y)) in game.flail_path(e).into_iter().enumerate() {
                let c = palette::lerp(high, (40, 40, 60), k as f32 / 10.0);
                for a in 0..6 {
                    let a = a as f32 / 6.0 * TAU + tick * 0.3;
                    canvas.dot((x + a.cos() * 2.0) as i32, (y + a.sin() * 2.0) as i32, palette::rgb(c));
                }
            }
        }
        Kind::Lander if !e.landed() => {
            // thrust against the way it is coming down
            let (w, h) = e.kind.size();
            let (x, y) = (e.x + w / 2.0, if e.ceiling { e.y + h + 1.0 } else { e.y - 1.0 });
            let dir = if e.ceiling { 1.0 } else { -1.0 };
            for i in 0..4 {
                if !(game.tick + i).is_multiple_of(3) {
                    canvas.dot((x + (i as f32 - 1.5)) as i32, (y - dir * (i % 2) as f32) as i32, palette::rgb(engine));
                }
            }
        }
        _ => {}
    }
}

/// What goes over an enemy: a puffer's spines, a sparker's crackle and
/// its discharge.
fn after_enemy(canvas: &mut Canvas, e: &crate::game::enemy::Enemy, tick: u64) {
    use std::f32::consts::TAU;
    let [_, high, _] = sprites::side_colors(e.side);
    match e.kind {
        Kind::Puffer if e.puff > 0.0 => {
            // spines standing out as it swells
            let (cx, cy) = e.aabb().center();
            let r0 = 6.0 + e.puff * crate::game::enemy::PUFF_GROW;
            for k in 0..14 {
                let a = k as f32 / 14.0 * TAU;
                for i in 0..(e.puff * 4.0) as i32 {
                    let r = r0 + i as f32;
                    canvas.dot((cx + a.cos() * r) as i32, (cy + a.sin() * r * 0.9) as i32, palette::rgb(palette::lerp(high, (255, 255, 255), 0.5)));
                }
            }
        }
        Kind::Sparker => {
            let (cx, cy) = e.aabb().center();
            let hash = |n: u64| ((n.wrapping_mul(2_654_435_761) >> 7) % 1000) as f32 / 1000.0;
            match e.shock() {
                // crackling: sparks jumping round it, more and more
                Some(false) => {
                    let n = (4.0 + e.shock_t() * 14.0) as u64;
                    for k in 0..n {
                        let a = hash(tick * 31 + k) * TAU;
                        let r = 5.0 + hash(tick * 17 + k * 7) * 6.0;
                        canvas.dot((cx + a.cos() * r) as i32, (cy + a.sin() * r) as i32, palette::rgb((200, 230, 255)));
                    }
                }
                // the discharge: jagged bolts out to its reach, and a ring
                Some(true) => {
                    let reach = crate::game::enemy::SPARK_REACH;
                    let out = (e.shock_t() * 3.0).min(1.0) * reach;
                    for b in 0..7u64 {
                        let mut a = b as f32 / 7.0 * TAU + hash(tick / 3 + b) * 0.8;
                        let (mut x, mut y) = (cx, cy);
                        let mut r = 0.0;
                        while r < out {
                            a += (hash(tick / 2 * 13 + b * 101 + r as u64) - 0.5) * 1.1;
                            x += a.cos() * 1.5;
                            y += a.sin() * 1.5 / 1.4;
                            r += 1.5;
                            let c = if (tick + r as u64).is_multiple_of(4) { (255, 255, 255) } else { (150, 200, 255) };
                            canvas.dot(x as i32, y as i32, palette::rgb(c));
                        }
                    }
                    for k in 0..40 {
                        if (k + tick).is_multiple_of(3) {
                            continue;
                        }
                        let a = k as f32 / 40.0 * TAU;
                        canvas.dot((cx + a.cos() * out) as i32, (cy + a.sin() * out / 1.4) as i32, palette::rgb((120, 170, 255)));
                    }
                }
                None => {}
            }
        }
        _ => {}
    }
}

/// A pylon pair's force field: a crackle of sparks while it warns, then a
/// wall of light, shimmering, with bright ripples running down it.
fn force_field(canvas: &mut Canvas, x: f32, y0: f32, y1: f32, live: bool, tick: u64) {
    let hash = |n: u64| ((n.wrapping_mul(2_654_435_761) >> 9) % 1000) as f32 / 1000.0;
    let mut y = y0;
    let mut k = 0u64;
    while y < y1 {
        if live {
            for dx in -1..=1 {
                let shimmer = ((y * 0.3 + tick as f32 * 0.25 + dx as f32).sin() + 1.0) * 0.5;
                let ripple = ((y - tick as f32 * 1.6).rem_euclid(14.0) < 2.0) as u8 as f32;
                let c = palette::lerp((70, 150, 255), (230, 250, 255), (shimmer * 0.6 + ripple).min(1.0));
                if dx == 0 || shimmer > 0.35 {
                    canvas.dot(x as i32 + dx, y as i32, palette::rgb(c));
                }
            }
        } else if hash(tick / 2 * 97 + k) < 0.35 {
            canvas.dot(x as i32 + (hash(tick + k * 3) * 3.0) as i32 - 1, y as i32, palette::rgb((150, 200, 255)));
        }
        y += 1.0;
        k += 1;
    }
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
        Tint::Steam => (215, 222, 235),
        Tint::Fire => (255, 150, 40),
        Tint::Signal => (255, 110, 230),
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
    fn shields_the_barrier_and_outcrops_draw() {
        use crate::game::enemy::{Enemy, Kind, Rank, Side};
        use crate::game::rng::Rng;
        let mut game = Game::new(4);
        game.start_at(2);
        let mut term = Terminal::new(TestBackend::new(100, 30)).unwrap();
        let play = play_area(Rect::new(0, 0, 100, 30));
        game.resize(play.width, play.height);
        game.terrain.h = game.h;
        // scroll to a stretch with an outcrop in view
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
    /// Not a check: pictures of the tunnel's outcrops, and of the fleet
    /// flying it, for looking at. `KAIKU_GALLERY=dir cargo test --release
    /// outcrop_gallery -- --ignored`.
    #[test]
    #[ignore]
    fn outcrop_gallery() {
        let Ok(dir) = std::env::var("KAIKU_GALLERY") else { return };
        let mut term = Terminal::new(TestBackend::new(100, 30)).unwrap();
        let play = play_area(Rect::new(0, 0, 100, 30));
        for sector in [2, 3, 4, 5, 8] {
            let mut game = (0..).map(|seed| {
                let mut g = Game::new(seed);
                g.resize(play.width, play.height);
                g.start_at(sector);
                g
            }).find(|g| g.terrain.style != crate::game::terrain::Style::Open).unwrap();
            game.terrain.h = game.h;
            for (k, scroll) in [0.0, 400.0, 800.0].into_iter().enumerate() {
                game.terrain.scroll = scroll;
                term.draw(|f| draw(f, &game, &Input::with_mode(Mode::Timing))).unwrap();
                std::fs::write(format!("{dir}/rock-{sector}-{k}.ppm"), ppm(term.backend().buffer())).unwrap();
            }
            // a minelayer at work
            if sector == 4 {
                let g = &mut game;
                g.enemies.clear();
                g.enemies.push(crate::game::enemy::Enemy::of(crate::game::enemy::Kind::Minelayer, crate::game::enemy::Side::Amber, g.w + 2.0, g.h / 2.0, g.w * 0.8, &mut crate::game::rng::Rng::new(3)));
                for _ in 0..60 * 9 {
                    g.ship.grace = 1.0;
                    g.ship.shield = 1.0;
                    g.update(&crate::input::Controls::default());
                }
                term.draw(|f| draw(f, g, &Input::with_mode(Mode::Timing))).unwrap();
                std::fs::write(format!("{dir}/minelayer.ppm"), ppm(term.backend().buffer())).unwrap();
            }
            // the newer kinds, each caught at its moment
            if sector == 2 {
                zoo(&mut term, &mut game, &dir);
            }
            // and in flight, the fleet among it
            for k in 0..3 {
                for _ in 0..60 * 15 {
                    game.ship.grace = 1.0;
                    game.ship.shield = 1.0;
                    game.update(&crate::input::Controls::default());
                }
                term.draw(|f| draw(f, &game, &Input::with_mode(Mode::Timing))).unwrap();
                std::fs::write(format!("{dir}/fleet-{sector}-{k}.ppm"), ppm(term.backend().buffer())).unwrap();
            }
        }
    }

    fn zoo(term: &mut Terminal<TestBackend>, game: &mut Game, dir: &str) {
        use crate::game::enemy::{Enemy, Kind, Side};
        use crate::game::rng::Rng;
        type Until = fn(&Game) -> bool;
        let scenes: [(&str, Until); 7] = [
            ("landers", |g| g.shots.iter().filter(|s| s.bolt == Bolt::Missile).count() >= 2),
            ("pylons", |g| g.fields().iter().any(|f| f.3) && g.tick.is_multiple_of(7)),
            ("puffer", |g| g.enemies.iter().any(|e| e.puff >= 1.0) && g.shots.len() >= 8 && g.tick.is_multiple_of(9)),
            ("catchers", |g| g.enemies.iter().any(|e| e.throw().is_some_and(|t| t.1 > 0.45))),
            ("sparker", |g| g.enemies.iter().any(|e| e.shock() == Some(true) && e.shock_t() > 0.5)),
            ("jellies", |g| g.state_t > 3.0 && g.enemies.iter().filter(|e| e.kind == Kind::Jelly && e.x < g.w - 20.0).count() >= 4),
            ("darters", |g| g.enemies.iter().filter(|e| e.dashing() && e.x < g.w - 10.0).count() >= 2),
        ];
        for (name, until) in scenes {
            game.enemies.clear();
            game.shots.clear();
            game.hush();
            let (w, h) = (game.w, game.h);
            let (sx, sy) = game.ship.center();
            let mut rng = Rng::new(5);
            let mut push = |e: Enemy| game.enemies.push(e);
            match name {
                "landers" => {
                    for (k, c) in [true, false, true].into_iter().enumerate() {
                        let mut e = Enemy::of(Kind::Lander, Side::Amber, w * (0.45 + 0.18 * k as f32), h / 2.0, w * (0.45 + 0.18 * k as f32), &mut rng);
                        e.ceiling = c;
                        push(e);
                    }
                }
                "pylons" => {
                    for c in [true, false] {
                        let mut e = Enemy::of(Kind::Pylon, Side::Jade, w * 0.6, if c { 0.0 } else { h - 10.0 }, w * 0.6, &mut rng);
                        (e.ceiling, e.link) = (c, 3);
                        push(e);
                    }
                    push(Enemy::gunship(Side::Jade, w * 0.8, h * 0.4, w * 0.8, &mut rng));
                }
                "puffer" => push(Enemy::of(Kind::Puffer, Side::Amber, sx + 40.0, sy - 5.0, 0.0, &mut rng)),
                "catchers" => {
                    for c in [true, false] {
                        let mut e = Enemy::of(Kind::Catcher, Side::Amber, w * 0.8, if c { h * 0.12 } else { h * 0.88 - 10.0 }, w * 0.8, &mut rng);
                        (e.ceiling, e.link) = (c, 4);
                        push(e);
                    }
                    let mut b = Enemy::of(Kind::Flail, Side::Amber, w * 0.8, h * 0.2, 0.0, &mut rng);
                    b.link = 4;
                    push(b);
                }
                "sparker" => push(Enemy::of(Kind::Sparker, Side::Jade, sx + 75.0, sy - 5.0, 0.0, &mut rng)),
                "jellies" => {
                    for k in 0..5 {
                        push(Enemy::of(Kind::Jelly, if k % 2 == 0 { Side::Jade } else { Side::Amber }, w * 0.55 + k as f32 * 18.0, h * 0.25 + (k * 7 % 5) as f32 * h * 0.12, 0.0, &mut rng));
                    }
                }
                _ => {
                    for k in 0..3 {
                        push(Enemy::of(Kind::Darter, Side::Jade, w + 2.0 + k as f32 * 20.0, h * (0.3 + 0.2 * k as f32), 0.0, &mut rng));
                    }
                }
            }
            let start = game.state_t;
            for _ in 0..60 * 12 {
                game.ship.grace = 1.0;
                game.ship.shield = 1.0;
                game.maws.clear();
                game.update(&crate::input::Controls::default());
                if game.state_t - start > 0.5 && until(game) {
                    break;
                }
            }
            term.draw(|f| draw(f, game, &Input::with_mode(Mode::Timing))).unwrap();
            std::fs::write(format!("{dir}/zoo-{name}.ppm"), ppm(term.backend().buffer())).unwrap();
        }
        // signals: one near and clear, one far and scrambled; an ironclad
        // being typed, letters in flight; then a wreck going down
        {
            use crate::game::enemy::{Enemy, Kind, Side};
            use crate::game::rng::Rng;
            game.enemies.clear();
            game.shots.clear();
            game.wrecks.clear();
            game.letters.clear();
            game.hush();
            let (w, h) = (game.w, game.h);
            let mut rng = Rng::new(8);
            game.ship.y = h * 0.45;
            game.enemies.push(Enemy::gunship(Side::Jade, w * 0.3, h * 0.2, w * 0.3, &mut rng));
            game.enemies.push(Enemy::gunship(Side::Amber, w * 0.85, h * 0.75, w * 0.85, &mut rng));
            game.enemies.push(Enemy::of(Kind::Ironclad, Side::Amber, w * 0.5, h * 0.45, w * 0.5, &mut rng));
            for _ in 0..3 {
                game.ship.grace = 1.0;
                game.update(&crate::input::Controls::default());
            }
            let iron = game.enemies.iter().find(|e| e.kind == Kind::Ironclad).and_then(|e| e.signal.as_ref()).map(|s| s.text).unwrap_or("");
            for c in iron.chars().take(4) {
                game.type_letter(c);
            }
            game.ship.grace = 1.0;
            game.update(&crate::input::Controls::default());
            game.ship.grace = 0.0;
            term.draw(|f| draw(f, game, &Input::with_mode(Mode::Timing))).unwrap();
            std::fs::write(format!("{dir}/zoo-signals.ppm"), ppm(term.backend().buffer())).unwrap();
            for c in iron.chars().skip(4) {
                game.type_letter(c);
            }
            for _ in 0..50 {
                game.ship.grace = 1.0;
                game.update(&crate::input::Controls::default());
            }
            game.ship.grace = 0.0;
            term.draw(|f| draw(f, game, &Input::with_mode(Mode::Timing))).unwrap();
            std::fs::write(format!("{dir}/zoo-wreck.ppm"), ppm(term.backend().buffer())).unwrap();
        }
        // the gun: warming, then overheated and venting
        game.enemies.clear();
        game.shots.clear();
        let fire = crate::input::Controls { fire: true, ..Default::default() };
        for (name, until) in [("heat-warm", 0.6f32), ("heat-over", 2.0)] {
            for _ in 0..60 * 10 {
                game.ship.grace = 1.0;
                game.update(&fire);
                if game.ship.heat >= until || (until > 1.0 && game.ship.overheated && game.ship.heat < 0.85) {
                    break;
                }
            }
            term.draw(|f| draw(f, game, &Input::with_mode(Mode::Timing))).unwrap();
            std::fs::write(format!("{dir}/zoo-{name}.ppm"), ppm(term.backend().buffer())).unwrap();
        }
    }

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
    fn the_hud_shows_the_guns_heat() {
        let mut game = Game::new(1);
        game.resize(100, 30);
        game.skip_cockpit();
        let cool = frame(&game, 100, 30);
        assert!(cool.contains("HEAT ▯▯▯▯▯▯▯▯"), "{cool}");
        game.ship.heat = 0.5;
        let warm = frame(&game, 100, 30);
        assert!(warm.contains("HEAT ▮▮▮▮▯▯▯▯"), "{warm}");
        if std::env::var("KAIKU_PRINT").is_ok() {
            println!("{}", warm.lines().rev().find(|l| l.contains("HEAT")).unwrap_or(""));
        }
        // and the muzzle glows red-hot ahead of the nose
        game.ship.heat = 1.0;
        let mut term = Terminal::new(TestBackend::new(100, 30)).unwrap();
        term.draw(|f| draw(f, &game, &Input::with_mode(Mode::Timing))).unwrap();
        let play = play_area(Rect::new(0, 0, 100, 30));
        let (nx, ny) = game.ship.nose();
        let cell = &term.backend().buffer()[(play.x + nx as u16 / 2, play.y + ny as u16 / 4)];
        assert!(matches!(cell.fg, ratatui::style::Color::Rgb(255, r, _) if r < 120), "{cell:?}");
    }

    #[test]
    fn a_signal_shows_over_its_ship_clear_when_near_scrambled_far() {
        use crate::game::enemy::{Enemy, Side};
        use crate::game::intercept::{Signal, FIRST_ID};
        use crate::game::rng::Rng;
        let mut game = Game::new(1);
        game.resize(100, 30);
        game.skip_cockpit();
        let (sx, sy) = game.ship.center();
        for (k, x) in [(0, sx + 30.0), (1, game.w - 20.0)] {
            let mut e = Enemy::gunship(Side::Jade, x, sy + 10.0, x, &mut Rng::new(1));
            e.signal = Some(Signal { id: FIRST_ID + k, text: if k == 0 { "flank" } else { "salvo" }, progress: 0, locked: false, flash: 0.0 });
            e.rolled = true;
            game.enemies.push(e);
        }
        let mut near = 0;
        let mut far = 0;
        for t in 0..20 {
            game.tick = t * 5;
            let f = frame(&game, 100, 30);
            near += usize::from(f.contains("flank"));
            far += usize::from(f.contains("salvo"));
        }
        assert_eq!(near, 20, "near: always clear");
        assert_eq!(far, 0, "far: scrambled");
    }

    #[test]
    fn every_kind_of_ship_draws() {
        use crate::game::enemy::{Enemy, Kind, Side};
        use crate::game::rng::Rng;
        let mut game = Game::new(3);
        let play = play_area(Rect::new(0, 0, 120, 34));
        game.resize(play.width, play.height);
        let kinds = [
            Kind::Scout,
            Kind::Gunship,
            Kind::Interceptor,
            Kind::Mine,
            Kind::Lancer,
            Kind::Jammer,
            Kind::Minelayer,
            Kind::Lander,
            Kind::Pylon,
            Kind::Puffer,
            Kind::Catcher,
            Kind::Flail,
            Kind::Sparker,
            Kind::Darter,
            Kind::Jelly,
            Kind::Ironclad,
            Kind::Carrier,
            Kind::Cruiser,
            Kind::Dreadnought,
        ];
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
