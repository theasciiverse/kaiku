<p align="center"><a href="https://asciiverse.sh"><img src="https://asciiverse.sh/img/logo.png" alt="Asciiverse: where text comes alive" width="396"></a></p>

> Part of [Asciiverse](https://asciiverse.sh), a free collection of over 400 terminal games and programs, old and new, installed and launched by one small client, [av](https://asciiverse.sh/get-av.html).

# Kaiku: Echoes Home

**THE WAR IS RAGING. AND YOU'RE ON THE WRONG SIDE OF IT.**

A savage blast has hurled your fighter far off course, deep into enemy
territory where no human has ever been. Two hostile fleets close in from
every side, and your only map home is Earth's old radio transmissions,
garbled and bouncing in the dark. Blast your way through, type the echoes
clear, and pick the right gate. Can you make it home?!

## Play

With [av](https://asciiverse.sh), the Asciiverse client:

```
av install kaiku
av play kaiku
```

To build it yourself: `cargo run --release`.

| Keys | |
|---|---|
| Arrows, or Ctrl+h/j/k/l | fly |
| Space | fire (hold) |
| a-z | type: lock onto an echo or a power-up's word, and decode it |
| Backspace | drop the lock (progress is kept) |
| Enter | smart bomb; on the map, fly on |
| Tab | dash: a burst of speed you can't be hit in |
| Esc | pause (y quits) |
| F1 | the controls card (the game waits) |
| F8 | sound and music on/off (`--mute` starts silent, `--no-music` keeps only the effects) |

**Two players:** plug in a gamepad and one flies while the other types.

| Gamepad (the pilot) | |
|---|---|
| Left stick or d-pad | fly (the stick in proportion) |
| Bottom face button (Xbox A, Switch B) | fire (hold); confirm on the map and the end screens |
| Right face button or left bumper | smart bomb |
| Left face button or right bumper | dash |
| Start / + | pause |
| Select / − | the controls card |

The pad rumbles: hard when you're hit, big for bombs and jumps, and a small
pulse when comms decodes an echo or claims a power-up.

The keyboard (comms) types the echoes and power-up words; it can still fly
too, so one player can do it all. Only SDL-mapped pads are used;
`KAIKU_ANY_PAD=1` accepts any.

- **Echoes** drift in garbled and flicker into clear. Type the first letter
  to lock on, then the rest. Spaces fill themselves in. A decoded echo is
  analysed; a jammed one rules out its gate.
- **Gates:** three at the end of every sector, and only one leads closer to
  home. A wrong gate is a detour, never the end.
- **Power-ups** fly in carrying a word: type it to claim the power-up, and
  don't shoot it. The words walk the keyboard row by row as you go. Ships you
  shoot down sometimes leave one behind too (a small glowing diamond, no
  word): fly into it. Bigger ships drop more often; carriers always do.
  Nine kinds: spread shot and drones go up to a second level, plus rapid
  fire, laser, homing missiles, a magnet for drops, shield, smart bombs and
  slow time; up to four drones, which fly with your weapons. The ship wears
  what it carries, and a shield raises a barrier of dots round it for a
  while. Hits wear power-ups off, the newest first: it tumbles away, and you
  can fly into it to catch it again, if a veteran ship doesn't take it
  first. The more you carry, the fewer come, and the faster it all goes.
- **Shields:** further on, ships come with a ring of dots round them that
  you have to shoot away before the hull takes a hit.
- **Spires** reach in from the walls from sector 2: stalactites,
  stalagmites, icicles and girders to fly round, and the tunnel narrows
  sector by sector. Rock stops shots. Some sectors are open space.
- **Wall crawlers** creep along the ceiling and floor and fire up at you.
- **The armory:** ships you shoot down leave capsules; type a power-up's
  word in the armory panel to buy it.
- **Flagships** lose their lance, guns, hangar and engines one by one as
  you shoot them off, and sinking any big ship clears the enemy fire in the
  air.
- **The pace** changes: cruising, rushes where the tunnel races and the war
  comes thicker, and slow drifts. A rush brings the gates sooner.
- **Big warships:** heavy cruisers with turrets above and below, and from
  sector 4 dreadnoughts, battleships a third of the tunnel long that ripple
  fire down their hulls and beam from the prow. Their hulls are solid: slip
  past, or sink one for its haul.
- **Boss sectors:** every third sector a fleet's flagship comes, and the
  gates wait until it falls. Further on the fleets send veterans and elites,
  so you'll want your power-ups.
- **Rift maws** (from sector 2) pull at your ship; let one swallow you and
  space folds, flinging you ahead along the sector. Shoot it down to stay
  in control.
- **The war:** two sides fighting each other as much as you. Watch for the
  interceptor's flash, the lancer's warning line, and the jammer that
  scrambles your echoes.

Terminals with the kitty keyboard protocol (kitty, foot, WezTerm, Ghostty
and others) give exact key presses and releases. Elsewhere Kaiku reads key
repeat timing; if held keys feel wrong, try `KAIKU_INPUT=latch`.

Three levels, chosen after the controls card and remembered: **cadet**
and **pilot** are for one person who flies and types alike, and the war
slows while they type (to a crawl for a cadet), with fewer and gentler
enemies, a tougher ship that recharges its shield, and more shields about;
**ace** is the full war, meant for two, one flying on a gamepad while the
other types.

Flags: `--level cadet|pilot|ace`, `--skip-intro`, `--sector N` (start in a
later sector), `--demo` (the game plays itself, as an ace; any key quits),
`--credits`, `--mute`, `--no-music`.

## Credits and sources

- **Echoes:** public-domain transmissions from NASA missions (Mercury,
  Gemini, Apollo) and John F. Kennedy's speeches. See `data/echoes.txt`.
- **Inspired by:** ZType, Typespeed, and *Gates of Zendocon* (Epyx, 1989),
  whose worlds are linked by gates. Homage only: no names, code or art taken.
- **Input:** the held-key layer is adapted from Asciiverse's Entity.
- **Music:** a tracker song plays under each sector: 40 songs by Zalza
  (*Back to the chipland*), Drozerix, K. Jose, Pip Malt, CHiPs, SoulDragon,
  Andreas Viklund, fisk0, null1024 and Djego Flochs, under CC BY, CC BY-SA,
  CC0 or in the public domain, and two of Kaiku's own made from its theme.
  Every song, its license and its source: [data/music/MUSIC.md](data/music/MUSIC.md)
  (shipped beside the game as MUSIC.md).
- **Song player:** [xmrs and xmrsplayer](https://codeberg.org/sbechet/xmrsplayer)
  by Sebastien Bechet (MIT); Kaiku carries xmrsplayer with a tempo control
  added (`vendor/xmrsplayer/KAIKU.md`).

Design notes are in `CLAUDE.md` and `docs/`.

## Licence

MIT; see [LICENSE](LICENSE).
