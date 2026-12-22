//! Tunnel walls: jagged bands along the top and bottom of the field, scrolling
//! with the flight. Each sector has its own style (open space in sector 1, for
//! the beginning, then rock, ice and the wreckage of the war). From sector 2
//! spires reach in from the walls too, stalactites and stalagmites (icicles
//! in ice, girders in the wreckage), longer and more often further on, to
//! fly round. Heights are a pure function of position, so nothing is stored
//! and a seed replays.

use super::rng::Rng;

/// Scroll speed, in dots per second: the middle star layer's.
const SCROLL: f32 = 24.0;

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
    /// the field's height in dots, which the spires' length is a share of
    pub h: f32,
    /// the chance a stretch of tunnel has a spire, and the longest share of
    /// the field one reaches out past the wall
    spires: f32,
    reach: f32,
    /// the deepest the walls reach in, as a share of the field's height
    walls: f32,
    seed: u64,
}

/// A spire every this many dots of tunnel at most.
const SPIRE_EVERY: f32 = 64.0;

impl Terrain {
    pub fn new(sector: u32, rng: &mut Rng) -> Terrain {
        let mut phase = || rng.range(0.0, std::f32::consts::TAU);
        let phases = [phase(), phase(), phase(), phase()];
        let seed = (rng.unit() * 1e9) as u64;
        // from sector 4 about one in five is open space, a breather between tunnels
        let open = sector == 1 || (sector >= 4 && Rng::new(seed ^ 0x0BE7).unit() < 0.2);
        let style = if open { Style::Open } else { [Style::Rock, Style::Ice, Style::Wreck][(sector as usize - 2) % 3] };
        let n = sector.saturating_sub(2) as f32;
        let (spires, reach, walls) = if open { (0.0, 0.0, 0.0) } else { ((0.35 + 0.08 * n).min(0.7), (0.2 + 0.02 * n).min(0.28), (0.1 + 0.015 * n).min(0.18)) };
        Terrain { style, scroll: 0.0, phases, h: 88.0, spires, reach, walls, seed }
    }

    /// The deepest the walls reach in, in dots: anything deeper is a spire.
    pub fn wall(&self) -> f32 {
        self.walls * self.h
    }

    /// The spire in the stretch of tunnel `i`, if there is one: its middle
    /// (in tunnel dots), half its width at the root, its length, and whether
    /// it hangs from the top.
    fn spire(&self, i: i64) -> Option<(f32, f32, f32, bool)> {
        let mut r = Rng::new(self.seed ^ (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        if r.unit() >= self.spires {
            return None;
        }
        let half = match self.style {
            Style::Ice => r.range(7.0, 10.0),
            Style::Wreck => r.range(6.0, 9.0),
            _ => r.range(10.0, 15.0),
        };
        let mid = i as f32 * SPIRE_EVERY + r.range(half + 4.0, SPIRE_EVERY - half - 4.0);
        let len = self.wall() * 0.7 + self.h * r.range(self.reach * 0.7, self.reach);
        Some((mid, half, len, r.unit() < 0.5))
    }

    /// A fixed roughness for the tunnel's pixel column `px` and spire `j`,
    /// from -1 to 1: the same every frame, so a spire keeps its shape.
    fn grain(&self, j: i64, px: i64, salt: u64) -> f32 {
        let mut r = Rng::new(self.seed ^ salt ^ (j as u64).wrapping_mul(0xA24B_AED4_963E_E407) ^ (px as u64).wrapping_mul(0x9FB2_1C65_1E98_DF25));
        r.unit() * 2.0 - 1.0
    }

    /// How far spires reach in at screen column `x`: (top, bottom). Shaped
    /// on the tunnel's own grid of half-block pixels (two dots wide), so a
    /// spire slides past whole rather than changing shape as it scrolls.
    fn spires_at(&self, x: f32) -> (f32, f32) {
        let px = ((x + self.scroll) / 2.0).floor();
        let u = px * 2.0 + 1.0;
        let i = (u / SPIRE_EVERY).floor() as i64;
        let (mut top, mut bottom) = (0.0f32, 0.0f32);
        for j in [i - 1, i, i + 1] {
            let Some((mid, half, len, hangs)) = self.spire(j) else { continue };
            // lopsided: one flank wider than the other
            let lean = 1.0 + 0.35 * self.grain(j, 0, 1);
            let side = if u < mid { half * lean } else { half / lean };
            let d = (u - mid).abs() / side;
            if d >= 1.0 {
                continue;
            }
            let px = px as i64;
            // knobs and ledges a few pixels wide, and grit on every column
            let knob = self.grain(j, px.div_euclid(2), 2);
            let ledge = self.grain(j, px.div_euclid(4), 4);
            let grit = self.grain(j, px, 3);
            let reach = match self.style {
                // a broken girder: square sides, a ragged end, bent plates
                Style::Wreck => len * (if d > 0.8 { 0.6 } else { 1.0 }) - 3.0 * grit.abs() - 2.0 * knob.max(0.0),
                // icicles: a cluster of drips, long and short side by side
                Style::Ice => len * (1.0 - d).powf(0.7) * (0.7 + 0.3 * knob.abs()) + 2.0 * grit,
                // rock: a heavy root, lumpy flanks, a blunt broken tip
                _ => (len * (1.0 - d * d).sqrt().min((1.0 - d) * 1.8) * (0.9 + 0.1 * ledge) + 3.0 * knob * d.max(0.3) + 2.0 * grit).min(len),
            };
            if hangs {
                top = top.max(reach);
            } else {
                bottom = bottom.max(reach);
            }
        }
        // whole half-block pixels, so the outline steps cleanly
        ((top / 2.0).round() * 2.0, (bottom / 2.0).round() * 2.0)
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
        // rough at the edge, fixed to the tunnel like the spires
        let px = ((x + self.scroll) / 4.0).floor() as i64;
        let (mut top, mut bottom) = (wave(p[0], p[1]) - 1.5 * self.grain(-1, px, 5).abs(), wave(p[2], p[3]) - 1.5 * self.grain(-2, px, 6).abs());
        // wreckage comes in jagged chunks rather than smooth rock
        if self.style == Style::Wreck {
            let chunk = ((x + self.scroll) / 8.0).floor();
            top = if (chunk as i64).rem_euclid(3) == 0 { top } else { top - 3.0 };
            bottom = if (chunk as i64).rem_euclid(4) == 1 { bottom } else { bottom - 3.0 };
        }
        let (st, sb) = self.spires_at(x);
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
        t.spires = 0.0;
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
    fn a_spire_keeps_its_shape_as_it_scrolls_past() {
        let mut t = Terrain::new(4, &mut Rng::new(4));
        let shape = |t: &Terrain| (0..400).map(|x| t.spires_at(x as f32 * 2.0 + 1.0)).collect::<Vec<_>>();
        let before = shape(&t);
        assert!(before.iter().any(|d| d.0 + d.1 > 0.0));
        // a little scroll moves no part of it; two dots move all of it one pixel
        t.scroll += 0.4;
        assert_eq!(shape(&t), before);
        t.scroll += 1.6;
        assert_eq!(shape(&t)[..399], before[1..]);
    }

    #[test]
    fn spires_reach_in_but_always_leave_a_way_through() {
        for sector in [2, 3, 4, 9] {
            let t = (0..).map(|k| Terrain::new(sector, &mut Rng::new(k))).find(|t| t.style != Style::Open).unwrap();
            let mut longest: f32 = 0.0;
            for x in 0..4000 {
                let (top, bottom) = t.depth(x as f32);
                longest = longest.max(top).max(bottom);
                assert!(t.h - top - bottom > t.h * 0.38, "room to pass at {x} in sector {sector}");
            }
            assert!(longest > t.h * 0.12 && longest <= t.h * 0.42, "sector {sector} has spires, not too long: {longest}");
        }
        assert!((0..4000).all(|x| Terrain::new(1, &mut Rng::new(1)).depth(x as f32) == (0.0, 0.0)), "sector 1 is open");
    }
}
