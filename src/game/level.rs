//! How hard the war is. Ace is the game as tuned for two, one flying with a
//! gamepad while the other types; Pilot and Cadet are for one person doing
//! both, with the war slowing while you type, fewer and gentler enemies, a
//! tougher ship and more shields about.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Cadet,
    Pilot,
    Ace,
}

/// What a level changes. Ace is all ones and noughts: the game as it is.
#[derive(Clone, Copy, Debug)]
pub struct Tuning {
    /// how fast the war runs while you type (enemies, their fire, echoes, pods)
    pub typing_war: f32,
    /// time between waves, times this
    pub wave_gap: f32,
    /// the war counts as this many sectors earlier: wave sizes, veterans and
    /// elites, enemy shields
    pub sectors_back: u32,
    /// time between an enemy's shots, times this
    pub fire_gap: f32,
    /// enemy shot speed, times this
    pub shot_speed: f32,
    /// what a hit takes off the shield, times this
    pub damage: f32,
    pub lives: u8,
    /// shield regained a second, in flight
    pub recharge: f32,
    /// the chance that a power-up which isn't a shield comes as a shield instead
    pub shields: f32,
    /// how hot each shot makes the gun, times this
    pub heat: f32,
}

pub const LEVELS: [Level; 3] = [Level::Cadet, Level::Pilot, Level::Ace];

impl Level {
    pub fn name(self) -> &'static str {
        match self {
            Level::Cadet => "cadet",
            Level::Pilot => "pilot",
            Level::Ace => "ace",
        }
    }

    /// One line on the level card.
    pub fn blurb(self) -> &'static str {
        match self {
            Level::Cadet => "one player, gently: the war crawls while you type",
            Level::Pilot => "one player, a real fight: the war slows as you type",
            Level::Ace => "two players: one flies with a gamepad, one types",
        }
    }

    pub fn parse(s: &str) -> Option<Level> {
        LEVELS.into_iter().find(|l| l.name() == s.trim().to_ascii_lowercase())
    }

    /// The level whose name starts with this letter.
    pub fn by_letter(c: char) -> Option<Level> {
        LEVELS.into_iter().find(|l| l.name().starts_with(c))
    }

    pub fn harder(self) -> Level {
        match self {
            Level::Cadet => Level::Pilot,
            _ => Level::Ace,
        }
    }

    pub fn easier(self) -> Level {
        match self {
            Level::Ace => Level::Pilot,
            _ => Level::Cadet,
        }
    }

    pub fn tuning(self) -> Tuning {
        match self {
            Level::Cadet => Tuning {
                typing_war: 0.3,
                wave_gap: 1.5,
                sectors_back: 3,
                fire_gap: 1.8,
                shot_speed: 0.7,
                damage: 0.6,
                lives: 5,
                recharge: 0.015,
                shields: 0.3,
                heat: 0.6,
            },
            Level::Pilot => Tuning {
                typing_war: 0.55,
                wave_gap: 1.2,
                sectors_back: 1,
                fire_gap: 1.35,
                shot_speed: 0.85,
                damage: 0.8,
                lives: 4,
                recharge: 0.007,
                shields: 0.15,
                heat: 0.8,
            },
            Level::Ace => Tuning {
                typing_war: 1.0,
                wave_gap: 1.0,
                sectors_back: 0,
                fire_gap: 1.0,
                shot_speed: 1.0,
                damage: 1.0,
                lives: 3,
                recharge: 0.0,
                shields: 0.0,
                heat: 1.0,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_level_is_named_and_found_by_its_letter() {
        for l in LEVELS {
            assert_eq!(Level::parse(l.name()), Some(l));
            assert_eq!(Level::by_letter(l.name().chars().next().unwrap()), Some(l));
        }
        assert_eq!(Level::parse("ACE"), Some(Level::Ace));
        assert_eq!(Level::by_letter('x'), None);
    }

    #[test]
    fn the_levels_go_from_gentle_to_hard() {
        let [c, p, a] = LEVELS.map(Level::tuning);
        assert!(c.typing_war < p.typing_war && p.typing_war < a.typing_war);
        assert!(c.damage < p.damage && p.damage < a.damage);
        assert!(c.lives > p.lives && p.lives > a.lives);
        assert!(c.fire_gap > p.fire_gap && p.fire_gap > a.fire_gap);
    }
}
