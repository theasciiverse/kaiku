//! The frame around the play area. Its look is a receiver listening for echoes:
//! the name echoing in the header over a Braille waveform, rounded borders in
//! the signal ramp, signal meters in the titles, a HUD line.

use super::palette::{self, CHROME_BG, DIM, TEXT, TRACE};
use crate::game::level::{Level, LEVELS};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};

pub const WORDMARK: &str = "KAIKU";
/// The name's echoes in the header, quieter each time.
pub const ECHO: &str = "kaiku";
pub const SUBTITLE: &str = "echoes home";

/// Rows of the bottom panel, borders included: three lines of content (the
/// armory's icons take two, its words the third).
pub const PANEL_ROWS: u16 = 5;
/// Width of the armory, borders included: a 5-cell slot for every power-up.
pub const POWERUP_COLS: u16 = crate::game::powerup::KINDS as u16 * 5 + 3;

/// The screen, top to bottom: header row, bordered play area, the bottom panel
/// (receiver for messages, power-up illustrations), HUD row.
pub struct Layout {
    pub header: Rect,
    pub frame: Rect,
    pub receiver: Rect,
    pub powerups: Rect,
    pub hud: Rect,
}

pub fn layout(area: Rect) -> Layout {
    let header = Rect { height: 1.min(area.height), ..area };
    let hud = Rect { y: area.bottom().saturating_sub(1), height: 1.min(area.height), ..area };
    let panel_y = area.bottom().saturating_sub(1 + PANEL_ROWS);
    let frame = Rect { y: area.y + 1, height: panel_y.saturating_sub(area.y + 1), ..area };
    let pw = POWERUP_COLS.min(area.width / 2);
    let receiver = Rect { y: panel_y, width: area.width - pw, height: PANEL_ROWS, ..area };
    let powerups = Rect { x: area.x + area.width - pw, y: panel_y, width: pw, height: PANEL_ROWS };
    Layout { header, frame, receiver, powerups, hud }
}

/// The play area inside a frame.
pub fn inner(frame: Rect) -> Rect {
    Rect { x: frame.x + 1, y: frame.y + 1, width: frame.width.saturating_sub(2), height: frame.height.saturating_sub(2) }
}

fn put(buf: &mut Buffer, x: u16, y: u16, s: &str, style: Style) -> u16 {
    let mut cx = x;
    for ch in s.chars() {
        if let Some(cell) = buf.cell_mut((cx, y)) {
            cell.set_char(ch).set_style(style);
        }
        cx += 1;
    }
    cx
}

/// Header: the name and its echoes, `KAIKU kaiku kaiku kaiku`, each fainter,
/// over a Braille waveform: the receiver's trace. `signal` (0..1) is the
/// strength of what the receiver hears; it sets the waveform's amplitude.
pub fn header(buf: &mut Buffer, area: Rect, tick: u64, signal: f32, song: Option<(&str, &str)>) {
    let bg = Style::default().bg(CHROME_BG);
    wave(buf, area, tick, signal);
    let mut x = put(buf, area.x + 1, area.y, " ", bg);
    // a slow glint runs along the name
    let glint = (tick / 6 % 40) as usize;
    for (i, ch) in WORDMARK.chars().enumerate() {
        let fg = if i == glint { palette::rgb(palette::SIGNAL[2]) } else { palette::ramp(&palette::SIGNAL, 0.55 + i as f32 * 0.08) };
        x = put(buf, x, area.y, &ch.to_string(), bg.fg(fg).add_modifier(Modifier::BOLD));
    }
    for (k, fade) in [0.55, 0.32, 0.16].into_iter().enumerate() {
        x = put(buf, x, area.y, " ", bg);
        let fg = palette::rgb(palette::lerp(palette::CHROME_BG_RGB, palette::SIGNAL[1], fade));
        let style = if k == 0 { bg.fg(fg).add_modifier(Modifier::BOLD) } else { bg.fg(fg) };
        x = put(buf, x, area.y, ECHO, style);
    }
    let end = put(buf, x, area.y, " ", bg);
    let sub = format!(" {SUBTITLE} ");
    let sx = area.right().saturating_sub(sub.chars().count() as u16 + 2);
    put(buf, sx, area.y, &sub, bg.fg(DIM).add_modifier(Modifier::ITALIC));
    // the song playing, by its composer, just before the subtitle
    if let Some((title, by)) = song {
        let room = sx.saturating_sub(end + 4) as usize;
        let mut text = format!("\u{266a} {title} \u{00b7} {by}");
        if text.chars().count() > room {
            text = format!("\u{266a} {title}");
        }
        if text.chars().count() <= room {
            let w = text.chars().count() as u16 + 2;
            let at = put(buf, sx - w - 2, area.y, " ", bg);
            let at = put(buf, at, area.y, &text[..text.find(' ').unwrap_or(0)], bg.fg(TRACE));
            let rest = &text[text.find(' ').unwrap_or(0)..];
            let (t, b) = rest.split_once(" \u{00b7} ").map_or((rest, None), |(t, b)| (t, Some(b)));
            let at = put(buf, at, area.y, t, bg.fg(TEXT));
            let at = match b {
                Some(b) => {
                    let at = put(buf, at, area.y, " \u{00b7} ", bg.fg(DIM));
                    put(buf, at, area.y, b, bg.fg(DIM).add_modifier(Modifier::ITALIC))
                }
                None => at,
            };
            put(buf, at, area.y, " ", bg);
        }
    }
}

/// One row of Braille waveform across `area`.
fn wave(buf: &mut Buffer, area: Rect, tick: u64, signal: f32) {
    let amp = 0.35 + signal.clamp(0.0, 1.0) * 1.6;
    for cx in area.left()..area.right() {
        let mut bits = 0u32;
        for sub in 0..2u16 {
            let t = (cx * 2 + sub) as f32 * 0.31 - tick as f32 * 0.07;
            // a carrier plus a slower swell; with no signal it is a low hum
            let v = (t.sin() * 0.7 + (t * 0.23).sin() * 0.3) * amp;
            let row = (1.5 + v).round().clamp(0.0, 3.0) as usize;
            bits |= [[0x01, 0x02, 0x04, 0x40], [0x08, 0x10, 0x20, 0x80]][sub as usize][row];
        }
        let ch = char::from_u32(0x2800 + bits).unwrap_or(' ');
        put(buf, cx, area.y, &ch.to_string(), Style::default().fg(TRACE).bg(CHROME_BG));
    }
}

/// Rounded border whose colour runs along the signal ramp from left to right.
pub fn border(buf: &mut Buffer, frame: Rect) {
    if frame.width < 2 || frame.height < 2 {
        return;
    }
    let w = (frame.width - 1).max(1) as f32;
    let style = |x: u16| Style::default().fg(palette::ramp(&palette::SIGNAL, (x - frame.x) as f32 / w)).bg(CHROME_BG);
    let (l, r, t, b) = (frame.left(), frame.right() - 1, frame.top(), frame.bottom() - 1);
    for x in l..=r {
        let (top, bottom) = match x {
            _ if x == l => ('╭', '╰'),
            _ if x == r => ('╮', '╯'),
            _ => ('─', '─'),
        };
        put(buf, x, t, &top.to_string(), style(x));
        put(buf, x, b, &bottom.to_string(), style(x));
    }
    for y in t + 1..b {
        put(buf, l, y, "│", style(l));
        put(buf, r, y, "│", style(r));
    }
}

/// A border with a title in its top edge: `╭─ RECEIVER ▂▄▆ ───`.
pub fn titled(buf: &mut Buffer, frame: Rect, title: &str) {
    border(buf, frame);
    if frame.width < title.chars().count() as u16 + 12 {
        return;
    }
    let bg = Style::default().bg(CHROME_BG);
    let x = put(buf, frame.x + 2, frame.y, &format!(" {} ", title.to_uppercase()), bg.fg(TEXT).add_modifier(Modifier::BOLD));
    let mut x = x;
    for (i, ch) in "▂▄▆".chars().enumerate() {
        x = put(buf, x, frame.y, &ch.to_string(), bg.fg(palette::ramp(&palette::SIGNAL, 0.3 + i as f32 * 0.3)));
    }
    put(buf, x, frame.y, " ", bg);
}

/// Fills a rect with the chrome background.
pub fn clear(buf: &mut Buffer, area: Rect) {
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            put(buf, x, y, " ", Style::default().bg(CHROME_BG));
        }
    }
}

pub fn text(buf: &mut Buffer, x: u16, y: u16, s: &str, style: Style) -> u16 {
    put(buf, x, y, s, style.bg(CHROME_BG))
}

/// What the HUD line shows.
pub struct Hud<'a> {
    pub shield: f32,
    pub lives: u8,
    pub bombs: u8,
    pub score: u32,
    pub multiplier: u32,
    /// the dash's cooldown, 0 (ready) to 1 (just used)
    pub dash: f32,
    /// the gun's heat, 0 to 1, and whether it overheated and is venting
    pub heat: f32,
    pub overheated: bool,
    pub tick: u64,
    /// on the right: e.g. the input mode when it isn't exact
    pub note: Option<&'a str>,
}

/// HUD line: shield bar, lives, smart bombs, score and chain multiplier, and
/// the note on the right.
pub fn hud(buf: &mut Buffer, area: Rect, h: &Hud) {
    let Hud { shield, lives, bombs, score, multiplier, dash, heat, overheated, tick, note } = *h;
    let bg = Style::default().bg(CHROME_BG);
    for x in area.left()..area.right() {
        put(buf, x, area.y, " ", bg);
    }
    let mut x = put(buf, area.x + 1, area.y, "SHIELD ", bg.fg(DIM));
    let segments = 10;
    let lit = (shield.clamp(0.0, 1.0) * segments as f32).round() as usize;
    for i in 0..segments {
        let fg = if i < lit { palette::ramp(&palette::SIGNAL[1..], i as f32 / 9.0) } else { TRACE };
        x = put(buf, x, area.y, if i < lit { "▰" } else { "▱" }, bg.fg(fg));
    }
    // HEAT fills cool to hot as the gun fires and drains as it cools;
    // overheated, it flashes red while the gun vents
    let blink = overheated && (tick / 8).is_multiple_of(2);
    let label = if blink { bg.fg(palette::rgb((255, 70, 50))).add_modifier(Modifier::BOLD) } else { bg.fg(DIM) };
    x = put(buf, x + 2, area.y, "HEAT ", label);
    let segments = 8;
    let lit = (heat.clamp(0.0, 1.0) * segments as f32).ceil() as usize;
    for i in 0..segments {
        let t = i as f32 / (segments - 1) as f32;
        let hot = palette::lerp(palette::lerp((90, 210, 130), (255, 190, 60), (t * 2.0).min(1.0)), (255, 60, 40), (t * 2.0 - 1.0).max(0.0));
        let fg = match () {
            _ if i >= lit => TRACE,
            _ if overheated => palette::rgb(if blink { (255, 70, 50) } else { (150, 40, 40) }),
            _ => palette::rgb(hot),
        };
        x = put(buf, x, area.y, if i < lit { "▮" } else { "▯" }, bg.fg(fg));
    }
    x = put(buf, x + 2, area.y, "LIVES ", bg.fg(DIM));
    for _ in 0..lives {
        x = put(buf, x, area.y, "▶ ", bg.fg(palette::rgb(palette::SIGNAL[2])));
    }
    // every bomb slot, carried or empty, so you always know what you have
    x = put(buf, x + 2, area.y, "BOMBS ", bg.fg(DIM));
    for i in 0..crate::game::powerup::MAX_BOMBS {
        let (mark, fg) = if i < bombs { ("●", palette::rgb((255, 96, 168))) } else { ("○", TRACE) };
        x = put(buf, x, area.y, mark, bg.fg(fg));
    }
    // DASH lights up when it's ready, and fills back in while it cools
    let ready = dash <= 0.0;
    let lit = ((1.0 - dash) * 4.0).floor() as usize;
    x = put(buf, x + 2, area.y, "DASH ", if ready { bg.fg(TEXT).add_modifier(Modifier::BOLD) } else { bg.fg(DIM) });
    for i in 0..4 {
        let fg = if ready || i < lit { palette::rgb(palette::SIGNAL[1]) } else { TRACE };
        x = put(buf, x, area.y, "▮", bg.fg(fg));
    }
    x = put(buf, x + 2, area.y, "SCORE ", bg.fg(DIM));
    x = put(buf, x, area.y, &format!("{score:07}"), bg.fg(TEXT).add_modifier(Modifier::BOLD));
    if multiplier > 1 {
        put(buf, x + 1, area.y, &format!("×{multiplier}"), bg.fg(palette::ramp(&palette::SIGNAL, multiplier as f32 / 8.0)).add_modifier(Modifier::BOLD));
    }
    // the note on the right gives way when the line is short: the score and
    // the gauges come first
    let left_end = x + if multiplier > 1 { 4 } else { 0 };
    let full = note.map(|n| format!("{n}  ·  f1 help "));
    for right in full.iter().map(String::as_str).chain(["f1 help "]) {
        let rx = area.right().saturating_sub(right.chars().count() as u16);
        if rx > left_end + 1 {
            put(buf, rx, area.y, right, bg.fg(DIM));
            break;
        }
    }
}

/// A small centred question box over the play area.
pub fn question(buf: &mut Buffer, area: Rect, text: &str) {
    let w = text.chars().count() as u16 + 4;
    if area.width < w || area.height < 3 {
        return;
    }
    let x = area.x + (area.width - w) / 2;
    let y = area.y + area.height / 2 - 1;
    let frame = Rect::new(x, y, w, 3);
    border(buf, frame);
    let style = Style::default().fg(TEXT).bg(CHROME_BG).add_modifier(Modifier::BOLD);
    put(buf, x + 1, y + 1, &format!(" {text} "), style);
}

/// A box of lines over the play area: the end-of-run summary. The first line
/// is the title; lines are (label, value) pairs, value-less lines are centred.
pub fn summary(buf: &mut Buffer, area: Rect, title: &str, lines: &[(String, String)], foot: &str) {
    let label_w = lines.iter().map(|l| l.0.chars().count()).max().unwrap_or(0);
    let value_w = lines.iter().map(|l| l.1.chars().count()).max().unwrap_or(0);
    let w = ((label_w + value_w + 3).max(title.len()).max(foot.len()) + 6) as u16;
    let h = lines.len() as u16 + 6;
    if area.width < w || area.height < h {
        // too small for the box: the title line alone
        question(buf, area, &format!("{title}  ·  {foot}"));
        return;
    }
    let x = area.x + (area.width - w) / 2;
    let y = area.y + (area.height - h) / 2;
    let frame = Rect::new(x, y, w, h);
    clear(buf, frame);
    titled(buf, frame, title);
    let bold = Style::default().bg(CHROME_BG).fg(TEXT).add_modifier(Modifier::BOLD);
    for (i, (label, value)) in lines.iter().enumerate() {
        let ly = y + 2 + i as u16;
        put(buf, x + 3, ly, label, Style::default().bg(CHROME_BG).fg(DIM));
        put(buf, x + 3 + label_w as u16 + 3, ly, value, bold);
    }
    let fx = x + (w - foot.chars().count() as u16) / 2;
    put(buf, fx, y + h - 2, foot, Style::default().bg(CHROME_BG).fg(palette::rgb(palette::SIGNAL[1])));
}

/// The controls: what, on the keys, on a pad.
pub const CONTROLS: [[&str; 3]; 7] = [
    ["fly", "arrows · ctrl+hjkl", "stick · d-pad"],
    ["fire", "space (hold)", "bottom button"],
    ["type echoes, words, signals", "a-z", ""],
    ["drop the lock", "backspace", ""],
    ["smart bomb", "enter", "right button · LB"],
    ["dash", "tab", "left button · RB"],
    ["pause · help · sound", "esc · f1 · f8", "start · select"],
];

/// The controls card: a three-column table in a box, with a line on
/// two-player play and a foot line (how to go on).
pub fn controls(buf: &mut Buffer, area: Rect, foot: &str) {
    let widths: Vec<usize> = (0..3).map(|c| CONTROLS.iter().map(|r| r[c].chars().count()).max().unwrap_or(0).max([0, 8, 7][c])).collect();
    let two = "two players: one flies on the pad, the other types on the keys";
    let inner_w = (widths.iter().sum::<usize>() + 6).max(two.chars().count()).max(foot.chars().count());
    let w = inner_w as u16 + 6;
    let h = CONTROLS.len() as u16 + 7;
    if area.width < w || area.height < h {
        // too small for the card: the essentials in one line
        question(buf, area, &format!("fly · space fire · a-z type · tab dash · enter bomb  ·  {foot}"));
        return;
    }
    let x = area.x + (area.width - w) / 2;
    let y = area.y + (area.height - h) / 2;
    let frame = Rect::new(x, y, w, h);
    clear(buf, frame);
    titled(buf, frame, "controls");
    let head = Style::default().bg(CHROME_BG).fg(DIM).add_modifier(Modifier::ITALIC);
    let cols = [x + 3, x + 3 + widths[0] as u16 + 3, x + 3 + (widths[0] + widths[1]) as u16 + 6];
    put(buf, cols[1], y + 1, "keyboard", head);
    put(buf, cols[2], y + 1, "gamepad", head);
    for (i, row) in CONTROLS.iter().enumerate() {
        let ry = y + 2 + i as u16;
        put(buf, cols[0], ry, row[0], Style::default().bg(CHROME_BG).fg(DIM));
        put(buf, cols[1], ry, row[1], Style::default().bg(CHROME_BG).fg(TEXT).add_modifier(Modifier::BOLD));
        put(buf, cols[2], ry, row[2], Style::default().bg(CHROME_BG).fg(TEXT));
    }
    put(buf, x + 3, y + h - 4, two, Style::default().bg(CHROME_BG).fg(palette::rgb(palette::SIGNAL[1])).add_modifier(Modifier::ITALIC));
    let fx = x + (w - foot.chars().count() as u16) / 2;
    put(buf, fx, y + h - 2, foot, Style::default().bg(CHROME_BG).fg(palette::rgb(palette::SIGNAL[2])).add_modifier(Modifier::BOLD));
}

/// The level card after the controls: the three levels, the chosen one
/// marked, and how to choose.
pub fn levels(buf: &mut Buffer, area: Rect, chosen: Level, tick: u64) {
    let foot = "up/down or c, p, a  ·  enter to fly";
    let rows: Vec<(Level, String)> = LEVELS.iter().map(|&l| (l, format!("{:<6}  {}", l.name(), l.blurb()))).collect();
    let inner_w = rows.iter().map(|r| r.1.chars().count() + 4).max().unwrap_or(0).max(foot.chars().count());
    let w = inner_w as u16 + 6;
    let h = rows.len() as u16 * 2 + 5;
    if area.width < w || area.height < h {
        question(buf, area, &format!("level: {}  ·  c, p, a  ·  enter", chosen.name()));
        return;
    }
    let x = area.x + (area.width - w) / 2;
    let y = area.y + (area.height - h) / 2;
    let frame = Rect::new(x, y, w, h);
    clear(buf, frame);
    titled(buf, frame, "level");
    for (i, (l, line)) in rows.iter().enumerate() {
        let ry = y + 2 + 2 * i as u16;
        let on = *l == chosen;
        let style = if on {
            Style::default().bg(CHROME_BG).fg(palette::rgb(palette::SIGNAL[2])).add_modifier(Modifier::BOLD)
        } else {
            Style::default().bg(CHROME_BG).fg(DIM)
        };
        let mark = if on && (tick / 15).is_multiple_of(2) { "\u{25b8} " } else { "  " };
        put(buf, x + 3, ry, &format!("{mark}{line}"), style);
    }
    let fx = x + (w - foot.chars().count() as u16) / 2;
    put(buf, fx, y + h - 2, foot, Style::default().bg(CHROME_BG).fg(TEXT));
}
