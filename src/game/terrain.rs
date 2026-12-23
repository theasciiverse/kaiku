//! Tunnel walls: jagged bands along the top and bottom of the field, scrolling
//! with the flight. Each sector has its own style (open space in sector 1, for
//! the beginning, then rock, ice and the wreckage of the war). From sector 2
//! outcrops bulge in from the walls too (boulders, heaps of them, long
//! shelves that narrow the tunnel, and pinches from both sides; drifts and
//! blocks in ice, hulks and slabs in the wreckage), more often further on,
//! to fly round. Heights are a pure function of position, so nothing is stored
//! and a seed replays.

use super::rng::Rng;

/// Scroll speed, in dots per second: the middle star layer's.
pub const SCROLL: f32 = 24.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Style {
    Open,
    Rock,
    Ice,
    Wreck,
}

#[derive(Clone, Debug)]
pub struct Terrain {
    pub style: Style,
    /// how far the tunnel has scrolled, in dots
    pub scroll: f32,
    phases: [f32; 4],
    /// the field's height in dots, which the outcrops' reach is a share of
    pub h: f32,
    /// the chance a stretch of tunnel has an outcrop, and the longest share
    /// of the field one reaches out past the wall
    outcrops: f32,
    reach: f32,
    /// the deepest the walls reach in, as a share of the field's height
    walls: f32,
    seed: u64,
}

/// An outcrop every this many dots of tunnel at most.
const OUTCROP_EVERY: f32 = 96.0;

/// What an outcrop is: a lone boulder, a heap of them, a long shelf of rock
/// that narrows the tunnel for a stretch, or shelves top and bottom at once,
/// a pinch to thread.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shape {
    Boulder,
    Heap,
    Shelf,
    Pinch,
}

/// One outcrop: its middle (in tunnel dots), half its width at the root,
/// how far it reaches past nothing, whether it is on the ceiling (a pinch is
/// on both), and for a heap, its lobes: (offset as a share of `half`, half
/// width as a share, height as a share).
#[derive(Clone, Copy, Debug)]
struct Outcrop {
    shape: Shape,
    mid: f32,
    half: f32,
    len: f32,
    hangs: bool,
    lobes: [(f32, f32, f32); 3],
}

impl Terrain {
    pub fn new(sector: u32, rng: &mut Rng) -> Terrain {
        let mut phase = || rng.range(0.0, std::f32::consts::TAU);
        let phases = [phase(), phase(), phase(), phase()];
        let seed = (rng.unit() * 1e9) as u64;
        // from sector 4 about one in five is open space, a breather between tunnels
        let open = sector == 1 || (sector >= 4 && Rng::new(seed ^ 0x0BE7).unit() < 0.2);
        let style = if open { Style::Open } else { [Style::Rock, Style::Ice, Style::Wreck][(sector as usize - 2) % 3] };
        let n = sector.saturating_sub(2) as f32;
        let (outcrops, reach, walls) = if open { (0.0, 0.0, 0.0) } else { ((0.45 + 0.07 * n).min(0.75), (0.16 + 0.015 * n).min(0.22), (0.1 + 0.015 * n).min(0.18)) };
        Terrain { style, scroll: 0.0, phases, h: 88.0, outcrops, reach, walls, seed }
    }

    /// The deepest the walls reach in, in dots: anything deeper is an outcrop.
    pub fn wall(&self) -> f32 {
        self.walls * self.h
    }

    /// The outcrop in the stretch of tunnel `i`, if there is one.
    fn outcrop(&self, i: i64) -> Option<Outcrop> {
        let mut r = Rng::new(self.seed ^ (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        if r.unit() >= self.outcrops {
            return None;
        }
        // shelves and pinches narrow the tunnel for a stretch; boulders and
        // heaps bulge into it
        let roll = r.unit();
        let shape = match self.style {
            Style::Wreck => [(0.3, Shape::Boulder), (0.5, Shape::Heap), (0.8, Shape::Shelf), (1.0, Shape::Pinch)],
            Style::Ice => [(0.35, Shape::Boulder), (0.55, Shape::Heap), (0.85, Shape::Shelf), (1.0, Shape::Pinch)],
            _ => [(0.3, Shape::Boulder), (0.6, Shape::Heap), (0.85, Shape::Shelf), (1.0, Shape::Pinch)],
        }
        .into_iter()
        .find(|(p, _)| roll < *p)
        .map_or(Shape::Boulder, |s| s.1);
        let half = match shape {
            Shape::Boulder => r.range(11.0, 17.0),
            Shape::Heap => r.range(16.0, 26.0),
            Shape::Shelf | Shape::Pinch => r.range(26.0, 40.0),
        };
        let mid = i as f32 * OUTCROP_EVERY + r.range(half + 4.0, OUTCROP_EVERY - half - 4.0);
        let reach = self.h * r.range(self.reach * 0.6, self.reach);
        // the long ones reach in less: a shelf narrows, a pinch narrows from both sides
        let len = self.wall() * 0.7
            + reach
                * match shape {
                    Shape::Shelf => 0.7,
                    Shape::Pinch => 0.5,
                    _ => 1.0,
                };
        let mut lobes = [(0.0, 1.0, 1.0); 3];
        if shape == Shape::Heap {
            // a big one and two smaller, leaning on it
            lobes = [(r.range(-0.2, 0.2), r.range(0.55, 0.7), 1.0), (r.range(-0.75, -0.45), r.range(0.3, 0.45), r.range(0.45, 0.75)), (r.range(0.45, 0.75), r.range(0.3, 0.45), r.range(0.45, 0.75))];
        }
        Some(Outcrop { shape, mid, half, len, hangs: r.unit() < 0.5, lobes })
    }

    /// A fixed roughness for the tunnel's pixel column `px` and outcrop `j`,
    /// from -1 to 1: the same every frame, so an outcrop keeps its shape.
    fn grain(&self, j: i64, px: i64, salt: u64) -> f32 {
        let mut r = Rng::new(self.seed ^ salt ^ (j as u64).wrapping_mul(0xA24B_AED4_963E_E407) ^ (px as u64).wrapping_mul(0x9FB2_1C65_1E98_DF25));
        r.unit() * 2.0 - 1.0
    }

    /// Smooth lumps along the tunnel, from -1 to 1, `every` pixels apart:
    /// the bulges on a boulder's face, the rise and fall of a shelf's top.
    fn lumps(&self, j: i64, px: f32, every: f32, salt: u64) -> f32 {
        let at = px / every;
        let k = at.floor();
        let t = at - k;
        let t = t * t * (3.0 - 2.0 * t);
        let (a, b) = (self.grain(j, k as i64, salt), self.grain(j, k as i64 + 1, salt));
        a + (b - a) * t
    }

    /// How far outcrops reach in at screen column `x`: (top, bottom). Shaped
    /// on the tunnel's own grid of half-block pixels (two dots wide), so an
    /// outcrop slides past whole rather than changing shape as it scrolls.
    fn outcrops_at(&self, x: f32) -> (f32, f32) {
        let px = ((x + self.scroll) / 2.0).floor();
        let u = px * 2.0 + 1.0;
        let i = (u / OUTCROP_EVERY).floor() as i64;
        let (mut top, mut bottom) = (0.0f32, 0.0f32);
        for j in [i - 1, i, i + 1] {
            let Some(o) = self.outcrop(j) else { continue };
            // lopsided: one flank wider than the other
            let lean = 1.0 + 0.3 * self.grain(j, 0, 1);
            let side = if u < o.mid { o.half * lean } else { o.half / lean };
            let d = (u - o.mid) / side;
            if d.abs() >= 1.0 {
                continue;
            }
            let grit = self.grain(j, px as i64, 3);
            // a round bulge: full in the middle, curving down the sides
            let dome = |d: f32| (1.0 - d * d).max(0.0).powf(0.55);
            let profile = match o.shape {
                Shape::Boulder => dome(d),
                Shape::Heap => o.lobes.iter().map(|&(at, w, hgt)| dome((d - at) / w) * hgt).fold(0.0, f32::max),
                // a flat top on rounded shoulders
                Shape::Shelf | Shape::Pinch => {
                    let t = ((1.0 - d.abs()) / 0.3).min(1.0);
                    (t * (2.0 - t)).sqrt()
                }
            };
            let reach = match self.style {
                // wreckage: hulks and slabs, square edged, in plates
                Style::Wreck => {
                    let boxy = if profile > 0.35 { 1.0 } else { profile / 0.35 };
                    let plate = self.grain(j, (px as i64).div_euclid(4), 4);
                    (o.len * boxy * (0.9 + 0.1 * plate) / 3.0).round() * 3.0 - grit.abs()
                }
                // ice: smooth drifts and rounded blocks
                Style::Ice => o.len * profile * (0.94 + 0.06 * self.lumps(j, px, 5.0, 2)) + 0.5 * grit,
                // rock: lumpy, bulging, gritty
                _ => o.len * profile * (0.88 + 0.12 * self.lumps(j, px, 3.0, 2)) + 1.0 * grit,
            };
            let reach = reach.max(0.0);
            if o.shape == Shape::Pinch {
                // the far side a little shorter, its lumps its own
                let other = o.len * profile * (0.8 + 0.1 * self.lumps(j, px, 4.0, 7));
                top = top.max(if o.hangs { reach } else { other });
                bottom = bottom.max(if o.hangs { other } else { reach });
            } else if o.hangs {
                top = top.max(reach);
            } else {
                bottom = bottom.max(reach);
            }
        }
        // whole half-block pixels, so the outline steps cleanly
        ((top / 2.0).round() * 2.0, (bottom / 2.0).round() * 2.0)
    }

    /// The most the rock reaches in anywhere from `x0` to `x1` (screen dots):
    /// (top, bottom). What a ship that wide must keep clear of.
    pub fn band(&self, x0: f32, x1: f32) -> (f32, f32) {
        if self.style == Style::Open {
            return (0.0, 0.0);
        }
        let mut x = x0;
        let (mut top, mut bottom) = (0.0f32, 0.0f32);
        loop {
            let (t, b) = self.depth(x.min(x1));
            (top, bottom) = (top.max(t), bottom.max(b));
            if x >= x1 {
                return (top, bottom);
            }
            x += 2.0;
        }
    }

    pub fn update(&mut self, dt: f32) {
        self.scroll += SCROLL * dt;
    }

    /// How far the walls reach in at screen column `x` (dots): (top, bottom).
    pub fn depth(&self, x: f32) -> (f32, f32) {
        if self.style == Style::Open {
            return (0.0, 0.0);
        }
        let u = (x + self.scroll) * 0.045;
        let p = &self.phases;
        let wave = |a: f32, b: f32| {
            let v = (u + a).sin() * 0.6 + (u * 2.3 + b).sin() * 0.4;
            ((v * 0.5 + 0.5) * self.wall()).clamp(0.0, self.wall())
        };
        // rough at the edge, fixed to the tunnel like the outcrops
        let px = ((x + self.scroll) / 4.0).floor() as i64;
        let (mut top, mut bottom) = (wave(p[0], p[1]) - 1.5 * self.grain(-1, px, 5).abs(), wave(p[2], p[3]) - 1.5 * self.grain(-2, px, 6).abs());
        // wreckage comes in jagged chunks rather than smooth rock
        if self.style == Style::Wreck {
            let chunk = ((x + self.scroll) / 8.0).floor();
            top = if (chunk as i64).rem_euclid(3) == 0 { top } else { top - 3.0 };
            bottom = if (chunk as i64).rem_euclid(4) == 1 { bottom } else { bottom - 3.0 };
        }
        let (st, sb) = self.outcrops_at(x);
        (top.max(st).max(0.0), bottom.max(sb).max(0.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_sector_is_open_and_later_walls_stay_shallow() {
        let mut rng = Rng::new(1);
        assert_eq!(Terrain::new(1, &mut rng).depth(40.0), (0.0, 0.0));
        let mut t = Terrain::new(2, &mut rng);
        t.outcrops = 0.0;
        assert!(t.wall() > t.h * 0.08 && t.wall() < Terrain::new(9, &mut rng).wall(), "deeper further on");
        for x in 0..400 {
            let (top, bottom) = t.depth(x as f32);
            assert!(top <= t.wall() && bottom <= t.wall());
        }
        assert!((0..400).any(|x| t.depth(x as f32).0 > 2.0), "but they are there");
    }

    #[test]
    fn some_later_sectors_are_open_space() {
        let open = (0..200).filter(|&k| Terrain::new(4 + k % 20, &mut Rng::new(k as u64)).style == Style::Open).count();
        assert!((20..=60).contains(&open), "{open} of 200");
        assert!((0..50).all(|k| Terrain::new(2 + k % 2, &mut Rng::new(k as u64)).style != Style::Open), "not sectors 2 and 3");
    }

    #[test]
    fn an_outcrop_keeps_its_shape_as_it_scrolls_past() {
        let mut t = Terrain::new(4, &mut Rng::new(4));
        let shape = |t: &Terrain| (0..400).map(|x| t.outcrops_at(x as f32 * 2.0 + 1.0)).collect::<Vec<_>>();
        let before = shape(&t);
        assert!(before.iter().any(|d| d.0 + d.1 > 0.0));
        // a little scroll moves no part of it; two dots move all of it one pixel
        t.scroll += 0.4;
        assert_eq!(shape(&t), before);
        t.scroll += 1.6;
        assert_eq!(shape(&t)[..399], before[1..]);
    }

    #[test]
    fn outcrops_reach_in_but_always_leave_a_way_through() {
        for sector in [2, 3, 4, 9] {
            let t = (0..).map(|k| Terrain::new(sector, &mut Rng::new(k))).find(|t| t.style != Style::Open).unwrap();
            let mut longest: f32 = 0.0;
            for x in 0..4000 {
                let (top, bottom) = t.depth(x as f32);
                longest = longest.max(top).max(bottom);
                assert!(t.h - top - bottom > t.h * 0.38, "room to pass at {x} in sector {sector}");
            }
            assert!(longest > t.h * 0.12 && longest <= t.h * 0.42, "sector {sector} has outcrops, not too long: {longest}");
        }
        assert!((0..4000).all(|x| Terrain::new(1, &mut Rng::new(1)).depth(x as f32) == (0.0, 0.0)), "sector 1 is open");
    }
}
