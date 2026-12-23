# Changelog

## 1.2.0 (2026-12-23)

### Play
- Three levels, chosen on a card after the controls (arrows or the first
  letter, then Enter) and remembered between runs; `--level` sets one.
  **Ace** is the game as it was, meant for two (one flies on a gamepad,
  one types). **Pilot** and **cadet** are for one person doing both: after
  each letter typed the war slows (to 0.55 or 0.3 of its speed) and eases
  back over a second and a half; waves come less often and are counted
  from one or three sectors back (smaller, fewer veterans and elites,
  fewer shields); enemies fire less often and slower; hits take 0.8 or 0.6
  of the shield; the ship has 4 or 5 lives, and its shield recharges once
  untouched for 4 s (unless empty); and a power-up that isn't a shield
  comes as one by a chance of 0.15 or 0.3.
- The level shows on the route map and in the end-of-run summary.
- Outcrops instead of spires: boulders, heaps of boulders, long shelves that
  narrow the tunnel and pinches from both sides, reaching in less than the
  spires did (22% of the field at most, was 28%), in their own look in
  rock, ice and the wreckage, and drawn with a bevel so they look round.
- The enemy fleet keeps to the open tunnel, easing round the rock ahead.
  Jammers lurk under the rock at the edges (drawn beneath it, their rings
  showing) and swing out 40% of the field and back every seven seconds or
  so, to be shot.
- Mines, power-up pods and the power-ups ships leave hang where they are in
  the tunnel, hovering a little, and pass with it as it scrolls (they used
  to drift on their own, slower than the tunnel). Mine fields are a little
  smaller and looser to match.
- Minelayers, from sector 3: one holds on the right sweeping the tunnel top
  to bottom, letting a mine go about every second, a zigzag field to fly
  through.
- Seven new kinds of enemy, with art of their own and Braille effects:
  - **Jellies** (sector 1): blooms of glowing jellyfish trailing waving
    tendrils, swimming in sudden strokes and gliding to a stop.
  - **Darters** (sector 1): a sudden dash, a dead stop, a new heading, now
    and then a shot.
  - **Landers** (sector 2): fly in and come down on the rock, then stay with
    it and send slow homing missiles after you, which your fire can shoot
    down.
  - **Pylon pairs** (sector 2): crawl in on the ceiling and the floor, line
    up and raise a shimmering force field between them, on and off; it
    stops the ship and shots, until one pylon is shot down.
  - **Puffers** (sector 2): swell into a ball of spines when you come near,
    throwing ten out all round.
  - **Sparkers** (sector 2): crackle, then discharge jagged bolts all round
    them; they hurt only while discharging.
  - **Catchers** (sector 3): two throw a spiked ball between them in a wide
    swing toward you; down one, and the ball flies off loose.
- The autopilot waits out force fields while shooting at their pylons, and
  keeps clear of sparkers and the swinging ball.
- Gun heat: the gun heats as it fires (about 6.7 s of steady fire), shown
  by a HEAT bar in the HUD and a glow at the muzzle. Ease off and it cools
  fast; overheat it and it locks, steaming, until it has cooled all the way
  down, more slowly. Missiles stop with it; drones fly on. Rapid fire heats
  it no faster; a laser and spread a little. Cadet and pilot guns run cooler.
- Intercepts: typing is the second gun. Many enemy ships carry a signal, a
  word in its own magenta, scrambled far off and clearing as the ship comes
  near. Type it back: each letter flies at the ship, and the last one sinks
  it. A sunk ship burns, smokes and falls, crushing lighter ships it falls
  through, and blows up on the rock; it pays half again its points.
- Ironclads, from sector 1: armored warships every shot glances off. Only
  their signal, typed back, sinks them.
- The autopilot rests the trigger short of overheating and when nothing is
  ahead, and types back the signals it can read.

## 1.1.0 (2026-12-22)

### Play
- Three new power-ups: **laser** (heavy bolts that fly on through a kill),
  **homing missiles** and a **magnet** that draws drops in. Spread shot and
  drones now go up a second level: five shots, and a second drone below.
- The ship wears its power-ups: swept wings, twin barrels, a laser nose,
  missile racks and magnet horns, and a longer flame as the pace picks up.
- Hits wear power-ups off: every 0.35 of a shield's damage knocks the
  newest loose. It tumbles away and drifts back, to be caught again.
- The pace changes: cruising, rushes (the tunnel races, the war comes
  thicker, the gates come sooner) and slow drifts.
- Rift maws: from sector 2, a creature that pulls at the ship. Let it
  swallow you and space folds, flinging you ahead along the sector.
- Drones: up to four now, in formation, and they fly with the ship's
  weapons: its laser, faster fire with rapid, angled shots with spread, a
  missile each with missiles. They wear them too.
- Boss sectors: every third sector a fleet's flagship comes, with its
  bursts, barrages, beam and launches, and the gates wait until it falls.
  It replaces the carrier that guarded the gates.
- Big warships: heavy cruisers (from sector 2) fire both turrets at once,
  then a fan from the prow; dreadnoughts (from sector 4, outside boss
  sectors) cross the tunnel rippling fire from six turrets, then beam from
  the prow, and leave two power-ups and a cell when sunk. The big ships'
  hulls are solid: a ram hurts once and shoves you clear. A line over a
  hit big ship shows what's left of it.
- The war hardens as you go: veterans and elites (tougher, quicker to fire,
  aiming ahead of you), bigger waves, faster fire, and fleets that turn
  their guns on you more than on each other.
- The more you carry, the faster it goes: the tunnel runs up to half as
  fast again, and the war's ships and fire move up to a third quicker.
- Power-ups are fought for: the more you carry, the rarer pods and drops
  get; anyone's fire cracks a pod; veteran and elite ships take power-ups
  they fly over; hits wear them off sooner.
- Shields: from sector 2 some ships carry a ring of Braille dots that soaks
  up shots until it's shot away; a bomb strips it. The big warships and
  elites always have one, and flagships from the second.
- Barrier: a shield power-up draws a ring of dots round your ship, dot by
  dot; nothing gets through for six seconds, and it blinks before it goes.
- Spires: rough stalactites, stalagmites, icicles and girders reach in
  from the walls from sector 2, more often further on, and stop shots.
- Narrower tunnels, closing in sector by sector; from sector 4 some
  sectors are open space.
- The armory: kills leave capsules; type a power-up's word in the panel to
  buy it. The panel has a row more for the words.
- Wall crawlers: lines of small legged things on the ceiling and floor,
  firing at you.
- Flagship parts: shoot off the lance, guns, hangar and engines one by one,
  each stopping its attack.
- Sinking a big ship turns the enemy fire in the air into points and
  shield.
- Fix: the ship keeps its power-ups' look through the jump between sectors.

### Music
- A tracker song plays under every sector: 40 chiptunes from the scene
  (Zalza's *Back to the chipland*, Drozerix, K. Jose and more) and two of
  Kaiku's own, *Echoes* and *Far Side*, written as XM modules from its
  theme. Each run shuffles them from light to heavy as the journey goes on;
  the first sector always opens with Drozerix's *Cabin Fever!*.
- The songs play as written, and the fighting joins in on their rhythm:
  kills and big hits sound on the song's own kick and snare, landing on
  its rows. Over Kaiku's own two songs, a clear echo plays its theme on
  the song's lead.
- The top row names the song playing and its composer.
- Every song, its license and its source are in MUSIC.md; the credits roll
  names the composers and their songs.

## 1.0.0 (unreleased)

The first version of Kaiku: Echoes Home.

### The game
- A sideways shoot-'em-up with typing: blasted deep into enemy space, fight
  your way through two hostile fleets, decode garbled echoes of Earth's
  transmissions by typing them, and take the right gate home.
- **Echoes** flicker between noise and clear; the true one is the clearest,
  and clearer the nearer home. Lock on with a letter (ZType-style), and the
  next letter you need always shows. The receiver analyses each decoded echo
  and rules out the jammed ones.
- **Three gates** end every sector, and only one leads nearer home. A wrong
  gate is a detour, never game over. The field swings round through a gate,
  and a route map shows the way home.
- **The war:** two fleets that fight each other as much as you. Scouts,
  gunships, interceptors, mines, lancers, jammers and carriers, more of them
  sector by sector; a carrier guards the gates every third sector; tunnel
  walls from sector 2.
- **Power-ups:** word pods you type, and drops from ships you shoot down
  (power-ups and shield cells) that you fly into. Spread shot, rapid fire,
  shield, smart bombs, an escort drone, slow time.
- **Dash**, kill chains up to ×8, extra lives, a run summary and a saved high
  score.
- **The opening:** a Metroid-style story crawl, the controls, then a cockpit
  scene where you repair the receiver (the tutorial), with the war far off
  in the window.
- **Home:** Earth rises, the last echo plays clear, Earth's fighters fly out
  and form up around your ship, and a closing crawl welcomes you home a hero.
  Then how the run went, and the credits.

### Two players
- Plug in a gamepad: one flies on the pad (the pilot), the other types on the
  keys (comms). Either can also do it all alone. The pad rumbles.

### Sound
- All synthesised in the game: effects for every moment, and music that
  turns from chiptune into dark space ambient over the journey, with drums
  that follow the fighting and a theme heard in pieces until home.

### Terminal
- Exact key presses and releases with the kitty keyboard protocol; timing
  and latched modes elsewhere. ASCII, Braille and half-block graphics.
  F1 shows the controls.
- Flags: `--skip-intro`, `--sector N`, `--demo`, `--credits`, `--mute`,
  `--no-music`, `--version`.
