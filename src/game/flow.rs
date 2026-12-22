//! The tunnel's pace: stretches of cruising, rushes where the walls and stars
//! race past and the war comes thicker and faster, and slow drifts to catch
//! your breath. The pace moves the tunnel and everything drifting with it,
//! and how fast the sector goes by: a rush brings the gates sooner.

use super::rng::Rng;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pace {
    Cruise,
    Rush,
    Drift,
}

#[derive(Clone, Debug)]
pub struct Flow {
    pub pace: Pace,
    /// how fast the tunnel runs now, 1 at a cruise; eases toward the pace's
    pub speed: f32,
    /// seconds left of this stretch
    left: f32,
    /// a rush runs faster further from the start
    rush: f32,
}

impl Flow {
    pub fn new(sector: u32) -> Flow {
        let rush = if sector <= 1 { 1.5 } else { 1.9 };
        Flow { pace: Pace::Cruise, speed: 1.0, left: 9.0, rush }
    }

    fn target(&self) -> f32 {
        match self.pace {
            Pace::Cruise => 1.0,
            Pace::Rush => self.rush,
            Pace::Drift => 0.6,
        }
    }

    /// Runs the pace on; returns the new one when a stretch begins.
    pub fn update(&mut self, dt: f32, rng: &mut Rng) -> Option<Pace> {
        self.speed += (self.target() - self.speed) * (1.2 * dt).min(1.0);
        self.left -= dt;
        if self.left > 0.0 {
            return None;
        }
        let was = self.pace;
        // a rush or a drift always settles back to a cruise
        self.pace = match was {
            Pace::Cruise => {
                let r = rng.unit();
                if r < 0.45 {
                    Pace::Rush
                } else if r < 0.75 {
                    Pace::Drift
                } else {
                    Pace::Cruise
                }
            }
            _ => Pace::Cruise,
        };
        self.left = match self.pace {
            Pace::Cruise => rng.range(8.0, 14.0),
            Pace::Rush => rng.range(6.0, 9.0),
            Pace::Drift => rng.range(5.0, 8.0),
        };
        (self.pace != was).then_some(self.pace)
    }

    /// Calm, for the gates and the scenes between sectors.
    pub fn settle(&mut self) {
        self.pace = Pace::Cruise;
        self.left = f32::MAX;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pace_changes_and_every_rush_and_drift_settles_back() {
        let mut f = Flow::new(3);
        let mut rng = Rng::new(5);
        let mut seen = vec![];
        let (mut lo, mut hi) = (1.0f32, 1.0f32);
        for _ in 0..60 * 120 {
            if let Some(p) = f.update(1.0 / 60.0, &mut rng) {
                if let Some(&last) = seen.last() {
                    assert!(last == Pace::Cruise || p == Pace::Cruise, "{last:?} then {p:?}");
                }
                seen.push(p);
            }
            lo = lo.min(f.speed);
            hi = hi.max(f.speed);
        }
        assert!(seen.contains(&Pace::Rush) && seen.contains(&Pace::Drift), "{seen:?}");
        assert!(hi > 1.6 && lo < 0.75, "the speed follows: {lo}..{hi}");
    }
}
