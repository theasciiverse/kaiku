//! Half-block pixel art. One character is one pixel; `.` is transparent.

use super::canvas::Canvas;
use super::palette::{self, Rgb};
use crate::game::enemy::{Kind, Rank, Side};
use crate::game::powerup::{Loot, PowerUp};

/// The player's ship, nose to the right: 9×5 pixels (`SHIP_W`×`SHIP_H` dots).
pub const SHIP: [&str; 5] = [
    "cc.......", //
    ".bbww....",
    "fbwwwwwwy",
    ".bbww....",
    "cc.......",
];

/// Power-up illustrations for the bottom panel, 4×4 pixels (4×2 cells) each.
pub const POWERUPS: [(&str, [&str; 4]); crate::game::powerup::KINDS] = [
    ("spread", ["..yy", "yy..", "yy..", "..yy"]),
    ("rapid", ["....", "yy.y", "yy.y", "...."]),
    ("shield", [".cc.", "c..c", "c..c", ".cc."]),
    ("bomb", ["..f.", ".rr.", "rrrr", ".rr."]),
    ("drone", [".c..", "cwwy", "cwwy", ".c.."]),
    ("slow", ["cccc", ".cc.", ".cc.", "cccc"]),
    ("laser", ["....", "llll", "wwww", "...."]),
    ("missiles", ["oow.", "....", "....", "oow."]),
    ("magnet", ["m..m", "m..m", "m..m", ".mm."]),
];

/// What the ship wears for what it carries, drawn over its art: (column,
/// row, art) from the ship's top-left pixel. Spread swept wings, rapid twin
/// barrels, a laser's long nose, missile racks, magnet horns.
fn ship_parts(p: &crate::game::powerup::Powers) -> Vec<(i32, i32, &'static [&'static str])> {
    let mut v: Vec<(i32, i32, &'static [&'static str])> = Vec::new();
    if p.spread >= 1 {
        v.push((2, 0, &["yy"]));
        v.push((2, 4, &["yy"]));
    }
    if p.spread >= 2 {
        v.push((1, -1, &["yy"]));
        v.push((1, 5, &["yy"]));
    }
    if p.rapid {
        v.push((5, 1, &["yy", "..", "yy"]));
    }
    if p.laser {
        v.push((8, 2, &["lL"]));
    }
    if p.missiles {
        v.push((4, 0, &["o"]));
        v.push((4, 4, &["o"]));
    }
    if p.magnet {
        v.push((0, 1, &["m", ".", "m"]));
    }
    v
}

/// The player's ship as it flies: its art, what it carries, and a longer
/// flame as the tunnel speeds up.
pub fn draw_ship(canvas: &mut Canvas, p: &crate::game::powerup::Powers, speed: f32, x: i32, y: i32, tick: u64) {
    draw(canvas, &SHIP, x, y, tick);
    for (dx, dy, art) in ship_parts(p) {
        draw(canvas, art, x + dx, y + dy, tick);
    }
    let flame = ((speed - 1.0) * 3.0).round().clamp(0.0, 4.0) as i32;
    for i in 1..=flame {
        // a flicker that thins toward its tip
        if i < flame || !(tick / 3).is_multiple_of(2) {
            draw(canvas, &["f"], x - i, y + 2, tick + i as u64);
        }
    }
}

/// A power-up pod: a capsule whose core shows what it holds. 4×3 pixels.
pub const POD: [&str; 3] = [".oo.", "oXXo", ".oo."];
/// A power-up a ship left behind: a small diamond, no word on it. 3×3 pixels.
pub const DROP: [&str; 3] = [".o.", "oXo", ".o."];

/// A shield cell: a small cross in the shield's cyan. 3×3 pixels.
pub const CELL: [&str; 3] = [".c.", "ccc", ".c."];

/// A capsule for the armory: a little amber pill. 3×3 pixels.
pub const CAPSULE: [&str; 3] = ["ooo", "oXo", "ooo"];

/// The armory's amber.
pub const AMBER: (u8, u8, u8) = (255, 176, 60);

/// A drop pulses between its colour and white, so it catches the eye.
pub fn draw_drop(canvas: &mut Canvas, loot: Loot, x: i32, y: i32, tick: u64) {
    let kind = match loot {
        Loot::Power(kind) => kind,
        Loot::Cell => {
            let c = if (tick / 8).is_multiple_of(2) { (190, 236, 255) } else { (60, 210, 200) };
            draw_with(canvas, &CELL, x, y, |ch| (ch == 'c').then_some(c));
            return;
        }
        Loot::Capsule => {
            let core = if (tick / 6).is_multiple_of(2) { (255, 244, 210) } else { AMBER };
            draw_with(canvas, &CAPSULE, x, y, |ch| match ch {
                'o' => Some((176, 100, 30)),
                'X' => Some(core),
                _ => None,
            });
            return;
        }
    };
    let core = power_color(kind);
    let glint = if (tick / 8).is_multiple_of(2) { (255, 255, 255) } else { core };
    draw_with(canvas, &DROP, x, y, |c| match c {
        'o' => Some(glint),
        'X' => Some(core),
        _ => None,
    });
}

/// The escort drone, nose right. 4×2 pixels.
pub const DRONE: [&str; 2] = [".cw.", "cbwy"];

/// The colour a power-up shows in its pod and its word.
pub fn power_color(kind: PowerUp) -> Rgb {
    match kind {
        PowerUp::Spread | PowerUp::Rapid => (255, 230, 120),
        PowerUp::Shield | PowerUp::Slow => (90, 200, 255),
        PowerUp::Bomb => (255, 96, 168),
        PowerUp::Drone => (226, 232, 255),
        PowerUp::Laser => (255, 120, 220),
        PowerUp::Missile => (255, 160, 60),
        PowerUp::Magnet => (180, 120, 255),
    }
}

/// `hp` of `POD_HP` left: a hit shell darkens, so you see it cracking.
pub fn draw_pod(canvas: &mut Canvas, kind: PowerUp, hp: u8, flash: bool, x: i32, y: i32, tick: u64) {
    // the shell glints as it turns, and dims with every hit
    let bright = if (tick / 10).is_multiple_of(3) { (220, 236, 255) } else { (120, 150, 190) };
    let wear = 1.0 - hp as f32 / crate::game::powerup::POD_HP as f32;
    let shell = if flash { (255, 255, 255) } else { palette::lerp(bright, (60, 40, 50), wear * 0.8) };
    let core = power_color(kind);
    draw_with(canvas, &POD, x, y, |c| match c {
        'o' => Some(shell),
        'X' => Some(core),
        _ => None,
    });
}

/// A drone wears the ship's weapons too: spread fins, a rapid barrel, the
/// laser's pink tip, a missile.
pub fn draw_drone(canvas: &mut Canvas, p: &crate::game::powerup::Powers, x: i32, y: i32, tick: u64) {
    draw(canvas, &DRONE, x, y, tick);
    let mut parts: Vec<(i32, i32, &[&str])> = Vec::new();
    if p.spread > 0 {
        parts.push((1, -1, &["y"]));
        parts.push((1, 2, &["y"]));
    }
    if p.rapid {
        parts.push((3, 0, &["y"]));
    }
    if p.laser {
        parts.push((4, 1, &["L"]));
    }
    if p.missiles {
        parts.push((0, 0, &["o"]));
    }
    for (dx, dy, art) in parts {
        draw(canvas, art, x + dx, y + dy, tick);
    }
}

/// Enemy ships face left. `a` hull, `A` highlight, `e` engine, `k` dark.
pub const SCOUT: [&str; 3] = ["..aa.", "kAAae", "..aa."];
pub const GUNSHIP: [&str; 5] = ["...aa..", ".aaAAae", "kAAAAae", ".aaAAae", "...aa.."];
pub const INTERCEPTOR: [&str; 3] = ["..aaa.", "kAAAAe", "..aaa."];
pub const MINE: [&str; 3] = ["a.a", ".A.", "a.a"];
/// A wall crawler on the floor, facing left, its legs in two steps; on the
/// ceiling the same upside down. 4×3 pixels.
pub const CRAWLER: [[&str; 3]; 2] = [[".AA.", "aeAa", "k.k."], [".AA.", "aeAa", ".k.k"]];
pub const CRAWLER_UP: [[&str; 3]; 2] = [["k.k.", "aeAa", ".AA."], [".k.k", "aeAa", ".AA."]];

/// A crawler's art: which wall, and which step.
pub fn crawler_art(ceiling: bool, step: bool) -> &'static [&'static str] {
    let set = if ceiling { &CRAWLER_UP } else { &CRAWLER };
    &set[usize::from(step)]
}
pub const LANCER: [&str; 4] = ["...aaa.", "kkAAAae", "..AAAae", "...aaa."];
/// A minelayer: a squat hull with its rack of mines underneath. 7×4 pixels.
pub const MINELAYER: [&str; 4] = ["..aaa..", ".aAAAae", "kAAAAAe", ".a.a.a."];
/// A lander: flying in with its legs tucked, and down on the rock with
/// them splayed (drawn upside down on the ceiling). 6×4 pixels.
pub const LANDER: [&str; 4] = ["..aAa.", ".aAAAe", "kAgAAe", ".k..k."];
pub const LANDER_DOWN: [&str; 4] = [".aAAa.", "aAgAAa", ".kaak.", "k....k"];
/// A pylon, its emitter up (drawn upside down on the ceiling). 5×5 pixels.
pub const PYLON: [&str; 5] = ["..g..", ".aAa.", ".aga.", ".aAa.", "kaAak"];
/// A puffer, small (6×5) and puffed up (10×9).
pub const PUFFER: [&str; 5] = ["..aa..", ".aAAa.", "wkAAae", ".aAAa.", "..aa.."];
pub const PUFFER_BIG: [&str; 9] = ["...aaaa...", "..aAAAAa..", ".aAAgAAAa.", "aAAAAAAAAa", "wkAAAAAAAe", "aAAAAgAAAa", ".aAAAAAAa.", "..aAAAAa..", "...aaaa..."];
/// A catcher, its claws down (drawn upside down on the floor). 6×5 pixels.
pub const CATCHER: [&str; 5] = [".aAAa.", "aAgAAa", "kAAAAe", ".a..a.", "a....a"];
/// The spiked ball, in two turns of its spin. 4×4 pixels.
pub const FLAIL: [[&str; 4]; 2] = [["a..a", ".AA.", ".gA.", "a..a"], ["..a.", "aAA.", ".gAa", ".a.."]];
/// A sparker: a crackling star. 5×5 pixels.
pub const SPARKER: [&str; 5] = ["a.A.a", ".aga.", "AgwgA", ".aga.", "a.A.a"];
/// A darter: a dart with swept fins. 6×3 pixels.
pub const DARTER: [&str; 3] = ["a...aa", "kAgAAe", "a...aa"];
/// A jelly's bell, open and closed in its stroke: the dome first, its rim
/// flaring behind. 8×5 pixels.
pub const JELLY: [[&str; 5]; 2] = [
    ["...aaA..", ".aAAAAa.", "aAggAAAA", ".aAAAAa.", "...aaA.."],
    ["...aa...", "..aAAaA.", ".aAggAA.", "..aAAaA.", "...aa..."],
];
/// An ironclad: a riveted, plated hull with a turret above and below
/// either side of its glowing heart. 14×7 pixels.
pub const IRONCLAD: [&str; 7] = [
    "..kaaAAAAaak..",
    ".aAAkAAAAkAAa.",
    "kAAAAAAAAAAAAe",
    "kAkAkAgAkAkAAe",
    "kAAAAAAAAAAAAe",
    ".aAAkAAAAkAAa.",
    "..kaaAAAAaak..",
];
pub const JAMMER: [&str; 5] = [".A..A.", "..AA..", ".aaaa.", "aakkaa", ".aaaa."];
pub const CARRIER: [&str; 8] = [
    "....aaaaaaaa....",
    "..aaAAAAAAAAaa..",
    ".aAAAAkkkkAAAAae",
    "kAAAAAAAAAAAAAae",
    "kAAAAAAAAAAAAAae",
    ".aAAAAkkkkAAAAae",
    "..aaAAAAAAAAaa..",
    "....aaaaaaaa....",
];

/// A heavy cruiser: 16×7 pixels, lit from above: a turret over and under
/// amidships, gun ports along the prow, twin engines.
pub const CRUISER: [&str; 7] = [
    ".......kAk......",
    "....aaaaAaaaaa..",
    "..aaAAAAAAAAAAae",
    "kaAkAkAAAkkkAAee",
    "..aaaaaaaaaaaaae",
    "....kkkkakkkkk..",
    ".......kak......",
];

/// A dreadnought: 30×9 pixels, lit from above: a long wedge of a hull with
/// three turrets over and three under, a bridge tower, gun ports and a dark
/// bay, a keel, and a bank of engines.
pub const DREADNOUGHT: [&str; 9] = [
    "................kk............",
    "......kAk..kAk.kAAk....kAk....",
    "....aaaAaaaaAaaAAAAaaaaaAaaa..",
    "..aaAAAAAAAAAAAAAAAAAAAAAAAAaa",
    "kaAAAkAkAkAAAAAAAAkkkkAAAAAAee",
    "kaaaakakakaaaaaaaakkkkaaaaaaee",
    "..aaaaaaaaaaaaaaaaaaaaaaaaaaaa",
    "....kkkakkkkakkkkkkkkkkkakkk..",
    "......kak..kak.........kak....",
];

/// A fleet's flagship: 24×12 pixels, nose to the left: a pointed prow with
/// gun ports, a bridge tower above and below, the hangar amidships, and
/// engines astern.
pub const FLAGSHIP: [&str; 12] = [
    "..............kkk.......",
    "...........kkaAAak......",
    "......aaaaaaAAAAAAaaa...",
    "...aaaAAAAAAAAAAAAAAAaae",
    "kaaAAkAkAkAAAAAAAAAAAAae",
    "aAAAAAAAAAAkkkkkkAAAAAee",
    "aAAAAAAAAAAkkkkkkAAAAAee",
    "kaaAAkAkAkAAAAAAAAAAAAae",
    "...aaaAAAAAAAAAAAAAAAaae",
    "......aaaaaaAAAAAAaaa...",
    "...........kkaAAak......",
    "..............kkk.......",
];

/// The art for a kind of enemy.
pub fn enemy_art(kind: Kind) -> &'static [&'static str] {
    match kind {
        Kind::Scout => &SCOUT,
        Kind::Gunship => &GUNSHIP,
        Kind::Interceptor => &INTERCEPTOR,
        Kind::Mine => &MINE,
        Kind::Lancer => &LANCER,
        Kind::Jammer => &JAMMER,
        Kind::Minelayer => &MINELAYER,
        Kind::Carrier => &CARRIER,
        Kind::Cruiser => &CRUISER,
        Kind::Dreadnought => &DREADNOUGHT,
        Kind::Flagship => &FLAGSHIP,
        Kind::Crawler => &CRAWLER[0],
        Kind::Lander => &LANDER,
        Kind::Pylon => &PYLON,
        Kind::Puffer => &PUFFER,
        Kind::Catcher => &CATCHER,
        Kind::Flail => &FLAIL[0],
        Kind::Sparker => &SPARKER,
        Kind::Darter => &DARTER,
        Kind::Jelly => &JELLY[0],
        Kind::Ironclad => &IRONCLAD,
    }
}

/// A rift maw at its core `(cx, cy)` in dots: three arms of dots swirling
/// in, faint motes falling toward it from the edge of its pull, and a dark
/// core with a pale eye.
pub fn draw_maw(canvas: &mut Canvas, m: &crate::game::warp::Maw, tick: u64) {
    use crate::game::warp::{CORE, REACH};
    use std::f32::consts::TAU;
    let (cx, cy) = (m.x, m.y);
    let spin = m.age * 2.6;
    for arm in 0..3 {
        for k in 0..16 {
            let r = CORE + 1.5 + k as f32 * 1.4;
            let a = spin + arm as f32 * TAU / 3.0 + k as f32 * 0.32;
            let fade = k as f32 / 16.0;
            let c = palette::lerp((220, 140, 255), (70, 30, 110), fade);
            canvas.dot((cx + a.cos() * r) as i32, (cy + a.sin() * r) as i32, palette::rgb(c));
        }
    }
    // motes drawn in from the edge of its reach
    for i in 0..10 {
        let t = (m.age * 0.5 + i as f32 * 0.1).fract();
        let r = REACH * (1.0 - t) * 0.8 + CORE;
        let a = i as f32 * 2.4 + t * 3.0;
        canvas.dot((cx + a.cos() * r) as i32, (cy + a.sin() * r) as i32, palette::rgb(palette::lerp((50, 30, 80), (200, 150, 255), t)));
    }
    let (px, py) = ((cx / 2.0).round() as i32, (cy / 2.0).round() as i32);
    let flash = m.flash > 0.0;
    for dy in -2i32..=2 {
        for dx in -2i32..=2 {
            let d2 = dx * dx + dy * dy;
            if d2 > 5 {
                continue;
            }
            let c = match () {
                _ if flash => (255, 255, 255),
                _ if d2 == 0 => [(255, 230, 255), (200, 160, 255)][(tick / 6 % 2) as usize],
                _ if d2 <= 2 => (40, 10, 60),
                _ => (150, 70, 210),
            };
            canvas.pixel(px + dx, py + dy, palette::rgb(c));
        }
    }
}

/// A shield as a ring of Braille dots round `(cx, cy)` with radii `(rx, ry)`
/// in dots. `drawn` (0 to 1) is how much of it has drawn itself on, dot by
/// dot round from the top; `strength` (0 to 1) thins it out as it is shot
/// away; a light runs round it.
pub fn draw_ring(canvas: &mut Canvas, (cx, cy): (f32, f32), (rx, ry): (f32, f32), drawn: f32, strength: f32, color: Rgb, tick: u64) {
    use std::f32::consts::TAU;
    // about one dot every two and a half dots of its edge
    let n = ((TAU * ((rx * rx + ry * ry) / 2.0).sqrt()) / 2.5).round().max(8.0) as usize;
    let shown = (n as f32 * drawn.clamp(0.0, 1.0)).round() as usize;
    let run = (tick as usize / 2) % n;
    for k in 0..shown {
        // a weakened shield loses dots, the same ones each frame
        let keep = ((k * 37 + 11) % 100) as f32 / 100.0;
        if keep >= strength.max(0.15) {
            continue;
        }
        let a = -TAU / 4.0 + k as f32 / n as f32 * TAU;
        let near = (k + n - run) % n;
        let c = if near < 3 { palette::lerp(color, (255, 255, 255), 0.7 - near as f32 * 0.2) } else { color };
        canvas.dot((cx + a.cos() * rx).round() as i32, (cy + a.sin() * ry).round() as i32, palette::rgb(c));
    }
}

/// Hull, highlight and engine colours of a side.
pub fn side_colors(side: Side) -> [Rgb; 3] {
    match side {
        Side::Amber => [(214, 120, 40), (255, 196, 92), (255, 90, 40)],
        Side::Jade => [(40, 168, 120), (140, 250, 190), (90, 255, 230)],
    }
}

/// Draws an enemy; `flash` turns it white for the moment it is hit. A
/// veteran's hull is steel-plated; an elite's darker still, with a hot
/// glint running through its highlights.
pub fn draw_enemy(canvas: &mut Canvas, art: &[&str], side: Side, rank: Rank, flash: bool, (x, y): (i32, i32), tick: u64) {
    let [mut hull, mut high, mut engine] = side_colors(side);
    match rank {
        Rank::Line => {}
        Rank::Veteran => {
            hull = palette::lerp(hull, (150, 160, 175), 0.45);
            high = palette::lerp(high, (220, 228, 240), 0.35);
        }
        Rank::Elite => {
            hull = palette::lerp(hull, (60, 40, 70), 0.5);
            high = if (tick / 7).is_multiple_of(3) { (255, 240, 220) } else { palette::lerp(high, (255, 80, 80), 0.45) };
            engine = (255, 60, 60);
        }
    }
    // a glow that breathes, and a bright eye
    let glow = palette::lerp(high, (255, 255, 255), 0.45 + 0.4 * (tick as f32 * 0.18).sin());
    draw_with(canvas, art, x, y, |c| match c {
        _ if flash && c != '.' => Some((255, 255, 255)),
        'a' => Some(hull),
        'A' => Some(high),
        'e' => Some(engine),
        'k' => Some((60, 50, 74)),
        'g' => Some(glow),
        'w' => Some((250, 250, 255)),
        _ => None,
    });
}

/// A sunk ship going down: charred, with fire flickering through it, its
/// rows skewed as it noses over (`skew` pixels a row from the middle).
pub fn draw_charred(canvas: &mut Canvas, art: &[&str], (x, y): (i32, i32), skew: f32, tick: u64) {
    let mid = art.len() as f32 / 2.0;
    for (row, line) in art.iter().enumerate() {
        let dx = ((row as f32 - mid) * skew).round() as i32;
        for (col, ch) in line.chars().enumerate() {
            if ch == '.' {
                continue;
            }
            let hot = ((tick / 3) as usize + col * 7 + row * 13) % 5;
            let c = match (ch, hot) {
                ('A' | 'g' | 'w', 0) => (255, 210, 90),
                ('A' | 'g' | 'w', 1 | 2) => (230, 100, 30),
                ('e', _) => (200, 60, 20),
                (_, 0) => (150, 60, 30),
                _ => (60, 45, 45),
            };
            canvas.pixel(x + col as i32 + dx, y + row as i32, palette::rgb(c));
        }
    }
}

/// Draws an enemy upside down: on the ceiling, or a catcher on the floor.
pub fn draw_enemy_flipped(canvas: &mut Canvas, art: &[&str], side: Side, rank: Rank, flash: bool, at: (i32, i32), tick: u64) {
    let rows: Vec<&str> = art.iter().rev().copied().collect();
    draw_enemy(canvas, &rows, side, rank, flash, at, tick);
}

fn draw_with(canvas: &mut Canvas, art: &[&str], x: i32, y: i32, color: impl Fn(char) -> Option<Rgb>) {
    for (row, line) in art.iter().enumerate() {
        for (col, ch) in line.chars().enumerate() {
            if let Some(c) = color(ch) {
                canvas.pixel(x + col as i32, y + row as i32, palette::rgb(c));
            }
        }
    }
}

fn color(c: char, tick: u64) -> Option<Rgb> {
    Some(match c {
        'c' => (90, 200, 255),
        'b' => (70, 96, 190),
        'w' => (226, 232, 255),
        'y' => (255, 230, 120),
        'r' => (255, 96, 168),
        'l' => (255, 120, 220),
        // the laser's tip pulses
        'L' => [(255, 220, 250), (255, 120, 220)][(tick / 5 % 2) as usize],
        'o' => (255, 160, 60),
        'm' => [(180, 120, 255), (230, 190, 255)][(tick / 12 % 2) as usize],
        // engine flame flickers
        'f' => [(255, 140, 60), (255, 90, 40), (255, 200, 90)][(tick / 4 % 3) as usize],
        _ => return None,
    })
}

/// Draws a sprite with its top-left at half-block pixel (x, y).
pub fn draw(canvas: &mut Canvas, art: &[&str], x: i32, y: i32, tick: u64) {
    draw_faded(canvas, art, x, y, tick, 0.0);
}

/// Draws a sprite flipped left to right: an escort flying away from Earth.
pub fn draw_mirrored(canvas: &mut Canvas, art: &[&str], x: i32, y: i32, tick: u64) {
    let flipped: Vec<String> = art.iter().map(|l| l.chars().rev().collect()).collect();
    let rows: Vec<&str> = flipped.iter().map(String::as_str).collect();
    draw(canvas, &rows, x, y, tick);
}

/// Draws a sprite faded towards the chrome background by `fade` (0 = full
/// colour): power-ups the ship doesn't have show as dim silhouettes.
pub fn draw_faded(canvas: &mut Canvas, art: &[&str], x: i32, y: i32, tick: u64, fade: f32) {
    draw_with(canvas, art, x, y, |ch| color(ch, tick).map(|c| palette::lerp(c, palette::CHROME_BG_RGB, fade)));
}
