//! The bottom panel: the receiver, where long echoes and ship-to-ship messages
//! are decoded, and the armory: the power-ups, and the words that buy them.

use super::canvas::Canvas;
use super::chrome;
use super::echoes;
use crate::game::cockpit::Step;
use crate::game::echo::{EchoState, Verdict};
use crate::game::sector::Phase;
use crate::game::powerup::CAPSULES;
use crate::game::{Game, State};

/// What the receiver hears on arrival.
const HOME_ECHO: (&str, &str) = ("we leave as we came", "Apollo 17 · 1972");
use super::palette::{self, CHROME_BG, DIM, TRACE};
use super::sprites;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};

/// Cheap per-cell hash for static noise, so it shimmers but replays.
fn noise(x: u16, tick: u64) -> u32 {
    let mut h = (x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (tick / 3).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    h ^= h >> 29;
    h as u32
}

/// The receiver box. Line one is what the receiver hears: the echo being
/// decoded, a jump result, or static. Line two lists what has been decoded.
pub fn receiver(buf: &mut Buffer, area: Rect, game: &Game) {
    chrome::clear(buf, area);
    chrome::titled(buf, area, "receiver");
    if area.height < 4 || area.width < 20 {
        return;
    }
    let inner = chrome::inner(area);
    let clip = Rect { x: inner.x + 1, width: inner.width.saturating_sub(2), ..inner };
    let label = Style::default().fg(DIM).add_modifier(Modifier::BOLD);
    let x = chrome::text(buf, clip.x, inner.y, "RX ", label);
    let cockpit_echo = game.cockpit.as_ref().filter(|c| matches!(c.step, Step::Echo | Step::Done)).map(|c| &c.echo);
    let locked = cockpit_echo.or_else(|| game.typing.lock.and_then(|id| game.sector.echo(id)).filter(|e| e.state == EchoState::Drifting));
    // in range: on screen, not still entering off the edge
    let drifting = game.sector.echoes.iter().any(|e| e.state == EchoState::Drifting && e.x < game.w);
    if game.state == State::Home {
        // the last echo: perfectly clear and steady
        let x = chrome::text(buf, x, inner.y, HOME_ECHO.0, Style::default().fg(palette::rgb(palette::SIGNAL[2])).add_modifier(Modifier::BOLD));
        chrome::text(buf, x + 2, inner.y, HOME_ECHO.1, Style::default().fg(DIM));
        chrome::text(buf, clip.x, inner.y + 1, "◉ home", Style::default().fg(palette::rgb(palette::SIGNAL[2])));
        return;
    }
    if let Some(e) = locked {
        let cells = echoes::cells(e, game.tick);
        echoes::put_cells(buf, x as i32, inner.y, &cells, clip);
        meter(buf, x + cells.len() as u16 + 2, inner.y, e.clarity, clip);
    } else if let Some((note, _)) = &game.power_note {
        chrome::text(buf, x, inner.y, note, Style::default().fg(palette::rgb((255, 230, 120))).add_modifier(Modifier::BOLD));
    } else if let Some((note, _)) = &game.note {
        chrome::text(buf, x, inner.y, note, Style::default().fg(palette::rgb(palette::SIGNAL[2])));
    } else if let Some(line) = game.chatter.line().filter(|_| !drifting) {
        // the war, talking to itself
        let color = palette::rgb(super::sprites::side_colors(line.side)[1]);
        let x = chrome::text(buf, x, inner.y, line.callsign, Style::default().fg(color).add_modifier(Modifier::BOLD));
        let cells: Vec<(char, Style)> = format!("  {}", line.words).chars().map(|c| (c, Style::default().fg(DIM).add_modifier(Modifier::ITALIC))).collect();
        echoes::put_cells(buf, x as i32, inner.y, &cells, clip);
    } else if drifting && game.sector.echoes.iter().any(|e| e.jam > 0.0) {
        chrome::text(buf, x, inner.y, "⚠ jamming · shoot the jammer to clear the echoes", Style::default().fg(palette::rgb((255, 196, 92))).add_modifier(Modifier::BOLD));
    } else if drifting {
        chrome::text(buf, x, inner.y, "echoes in range · type to lock on", Style::default().fg(palette::rgb(palette::SIGNAL[1])).add_modifier(Modifier::ITALIC));
    } else {
        statics(buf, x, inner.y, clip.right(), game.tick);
    }
    // line two: decoded echoes, newest first, with their sources
    let mut x = clip.x;
    let decoded: Vec<_> = game.sector.echoes.iter().rev().filter(|e| e.state == EchoState::Decoded).collect();
    if decoded.is_empty() {
        let hint = if game.sector.phase == Phase::Portals { "gates open · fly into one" } else { "··· listening ···" };
        chrome::text(buf, x, inner.y + 1, hint, Style::default().fg(TRACE));
    }
    for e in decoded {
        if x >= clip.right() {
            break;
        }
        // the analysis: a spinner, then the verdict
        let (mark, verdict, fg) = match e.verdict() {
            Verdict::Pending => (echoes::SPINNER[(game.tick / 6) as usize % echoes::SPINNER.len()], "analysing", palette::rgb(palette::SIGNAL[1])),
            Verdict::Steady => ('◉', "steady", palette::rgb(palette::SIGNAL[2])),
            Verdict::Jammed => ('✕', "jammed", Color::Rgb(150, 92, 110)),
        };
        let jammed = e.verdict() == Verdict::Jammed;
        let text_fg = if jammed { DIM } else { palette::rgb(palette::SIGNAL[2]) };
        let mut cells = vec![(mark, Style::default().fg(fg)), (' ', Style::default())];
        cells.extend(e.text.chars().map(|c| (c, Style::default().fg(text_fg))));
        cells.extend(format!("  {}  ", e.source).chars().map(|c| (c, Style::default().fg(DIM))));
        cells.extend(verdict.chars().map(|c| (c, Style::default().fg(fg).add_modifier(Modifier::ITALIC))));
        echoes::put_cells(buf, x as i32, inner.y + 1, &cells, clip);
        x += cells.len() as u16 + 3;
    }
}

/// A small clarity meter: how strongly the echo points home.
fn meter(buf: &mut Buffer, x: u16, y: u16, clarity: f32, clip: Rect) {
    let lit = (clarity.clamp(0.0, 1.0) * 5.0).round() as usize;
    let cells: Vec<(char, Style)> = (0..5).map(|i| ('▰', Style::default().fg(if i < lit { palette::ramp(&palette::SIGNAL, i as f32 / 4.0) } else { TRACE }))).collect();
    echoes::put_cells(buf, x as i32, y, &cells, clip);
}

/// Static: "no signal" and sparse Braille noise, fading out.
fn statics(buf: &mut Buffer, x: u16, y: u16, end: u16, tick: u64) {
    let x = chrome::text(buf, x, y, "no signal ", Style::default().fg(DIM).add_modifier(Modifier::ITALIC));
    for cx in x..end {
        let n = noise(cx, tick);
        let ch = if n.is_multiple_of(3) { char::from_u32(0x2800 + (n >> 8) % 256).unwrap_or(' ') } else { ' ' };
        let t = (cx - x) as f32 / (end - x).max(1) as f32;
        let fg = palette::ramp(&[(100, 128, 148), (30, 64, 74)], t);
        chrome::text(buf, cx, y, &ch.to_string(), Style::default().fg(fg));
    }
}

/// The armory: every power-up's illustration, lit if the ship has it, and
/// under it the word that buys it and its price. Words you can afford glow
/// amber, with the letters typed so far in white; capsules held show on the
/// border.
pub fn powerups(buf: &mut Buffer, area: Rect, game: &Game) {
    chrome::clear(buf, area);
    chrome::titled(buf, area, "armory");
    let inner = chrome::inner(area);
    if inner.height < 2 {
        return;
    }
    let owned = game.powers.owned();
    let tick = game.tick;
    let mut canvas = Canvas::new(inner.width, 2);
    for (i, (_, art)) in sprites::POWERUPS.iter().enumerate() {
        let x = 1 + i as i32 * 5;
        if x + 4 > inner.width as i32 {
            break;
        }
        let fade = if owned.get(i).copied().unwrap_or(false) { 0.0 } else { 0.72 };
        sprites::draw_faded(&mut canvas, art, x, 0, tick, fade);
    }
    canvas.blit(buf, Rect { height: 2, ..inner }, CHROME_BG);
    // capsules held, on the top border's right
    let pips: String = (0..CAPSULES).map(|k| if k < game.capsules { '◆' } else { '◇' }).collect();
    let px = area.right().saturating_sub(CAPSULES as u16 + 3);
    if px > area.x + 16 {
        let amber = palette::rgb(sprites::AMBER);
        chrome::text(buf, px, area.y, &pips, Style::default().fg(amber).bg(CHROME_BG));
    }
    if inner.height < 3 {
        return;
    }
    let y = inner.y + 2;
    for (i, s) in game.shelf.iter().enumerate() {
        let x = inner.x + 1 + i as u16 * 5;
        if x + 4 > inner.right() {
            break;
        }
        let price = game.price(s);
        let affordable = game.capsules >= price;
        let lit = palette::rgb(sprites::AMBER);
        let cells: Vec<(char, Style)> = s
            .word()
            .chars()
            .enumerate()
            .map(|(k, c)| {
                let fg = match () {
                    _ if !affordable => TRACE,
                    _ if k < s.progress => Color::White,
                    _ => lit,
                };
                let style = Style::default().fg(fg).bg(CHROME_BG);
                (c, if affordable { style.add_modifier(Modifier::BOLD) } else { style })
            })
            .chain(std::iter::once((SUPERSCRIPT[price as usize % 10], Style::default().fg(if affordable { DIM } else { TRACE }).bg(CHROME_BG))))
            .collect();
        echoes::put_cells(buf, x as i32, y, &cells, inner);
    }
}

/// Prices as superscript digits, tucked after each word.
const SUPERSCRIPT: [char; 10] = ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'];
