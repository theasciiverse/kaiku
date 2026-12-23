//! Cues: the moments the game wants heard and felt. The simulation only names
//! them; the main loop turns each into a sound (`audio.rs`) and, for the
//! pilot, a rumble (`pad.rs`). That keeps the game silent and testable.

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Cue {
    /// the player's gun
    Shot,
    /// a ship destroyed; `Big` for gunships, lancers, jammers, carriers
    Kill,
    BigKill,
    /// a mine bursting into shrapnel
    Shrapnel,
    ShieldHit,
    LifeLost,
    GameOver,
    /// a right letter typed, a wrong one
    Key,
    Miss,
    /// an echo typed out; a pod's word typed out; a pod shot to pieces
    Decoded,
    Claimed,
    PodBroken,
    Bomb,
    Dash,
    /// a lancer's warning line appears; its beam fires
    Warning,
    Beam,
    /// a jammer starts scrambling the echoes
    Jamming,
    GatesOpen,
    /// the receiver's verdict on a decoded echo
    Jammed,
    Steady,
    /// into a gate: the turn
    Jump,
    ExtraLife,
    /// a shield cell collected: one segment back
    Cell,
    Home,
    /// a letter of the opening crawl, or a repair answered in the cockpit
    Typewriter,
    Repaired,
    /// the tunnel speeds up
    Rush,
    /// a rift maw appears; it swallows the ship and space folds
    Rift,
    Warp,
    /// a power-up knocked off the ship by a hit
    PowerLost,
    /// a flagship arrives; a flagship falls
    Boss,
    BossDown,
    /// an enemy's shield shot away
    ShieldBreak,
    /// the ship's barrier rising round it
    Barrier,
    /// a capsule caught for the armory
    Capsule,
    /// a power-up bought from the armory
    Bought,
    /// a big ship sunk, and the enemy fire in the air with it
    Cancel,
    /// a minelayer letting a mine go
    Lay,
    /// a lander's missile away
    Missile,
    /// a pylon pair's force field rising
    Field,
    /// a sparker's discharge
    Zap,
    /// a puffer puffing up, its spines thrown out
    Puff,
    /// the gun overheated and locked; cooled and ready again
    Overheat,
    Cooled,
    /// a ship sunk by its signal; a wreck hitting the rock
    Sunk,
    Crash,
    /// a shot glancing off an ironclad's armor
    Glance,
}
