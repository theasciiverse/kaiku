# Kaiku: Mechanics Draft (v1)

First draft of how the game plays. It builds on the decisions in CLAUDE.md;
anything marked *(default)* is a proposal waiting for a playtest. English
only; the game teaches typing.

## The story in one breath

An interplanetary war is raging. A surge throws your ship far off course,
into a pocket of space where Earth's old transmissions bounce around as
garbled echoes. You repair the receiver and start catching them. **The
clearer an echo, the more it points home.** Decode the echoes, take the
right portals, and fly through the war's crossfire until you're home.
(Homage: *Gates of Zendocon*, see `research/2026-10-gates-of-zendocon.md`.)

## Controls

| Keys | Action |
|---|---|
| Arrows, Ctrl+h/j/k/l | Move (held; the input layer is adapted from Entity) |
| Space | Shoot (held = auto-fire) |
| a-z | Typing: lock and decode an echo, or claim a power-up |
| Backspace | Drop the current lock |
| Enter | Smart bomb *(default; a few per sector)* |
| Esc | Pause or quit (asks first, as in Entity) |

Typing and steering never conflict: plain letters are text; Ctrl+letters,
arrows and Space are flight.

## A sector, start to finish

A **sector** is one stage: one tunnel between two portals.

1. **Flight.** The tunnel scrolls right to left. Fleets of the two warring
   sides cross it: some hunt you, some fight each other, and some just pass
   through, firing. You move and shoot. This is the plain shmup, at about
   60-90 seconds a sector *(default)*.
2. **Power-ups.** Now and then a power-up pod drifts in, carrying a short
   word. Type the word to claim it. Shooting a pod destroys it, so keep your
   fire off it.
3. **Echoes.** Partway through, the receiver catches echoes: transmission
   snippets drifting across the field, garbled and flickering (see "Echoes").
   Usually two or three at once *(default)*. **One is true**, from the
   direction of home. The others are false, bounced off the war or faked by
   jammers.
4. **Decoding.** Type an echo's first letter to lock onto it, then keep
   typing. Each correct letter locks in clear. Only the letters are typed; spaces and
   punctuation fill themselves in (Space is the gun). A decoded echo shows its
   **clarity**, which is how strongly it points home.
5. **Gates.** At the end of every sector three gates open, one per echo,
   and **only one gets you closer to home**. A gate whose echo you decoded
   shows the echo's text and glows with its clarity; the others are blind
   (`???`) and look alike. Decoding late, after the gates open, still counts.
   **Gradual hints:** the receiver analyses each decoded echo for a few
   seconds. A jammed one is then marked `✕ jammed` and its gate is greyed
   out and crossed, so decoding one false echo leaves two gates and both
   leaves one. A true echo only reads `steady`, a strong hint and never a
   promise. Fly into a gate.
6. **The turn.** Entering a portal swings the whole field round in a Braille
   rotation animation. Play stays horizontal; the new tunnel's colours,
   walls and heading show where you are going.
7. **The map.** Between sectors, a route map shows where you are, the jumps
   you've taken, and how far home is. **The true portal shortens the way
   home; a false one lengthens it.** It is never game over.

## Echoes

- **Content:** a mashup of Earth's famous public-domain transmissions:
  - Apollo: "The Eagle has landed", "one small step", "Houston, we've had a
    problem", the Apollo 8 Christmas Eve reading.
  - JFK's "We choose to go to the Moon".
  - The Arecibo message, as a Braille picture echo.

  Snippets can cut between sources mid-line, like a radio jumping stations.
- **Display (readability tuned up):** garbled text, drawn as a mix of wrong letters, symbols and
  Braille noise, that flickers into full clear for a moment, still blinking.
  The player reads during the flickers. Typed letters stay clear.
- **Why the flicker matters:** the player can't type what they haven't read,
  so the challenge is catching the clear moments while flying.
- **Clarity:**
  - True echoes flicker clear more often and hold longer, and the garble gets
    thinner the closer you are to home.
  - False echoes flicker less, and some carry a tell: a broken phrase, wrong
    words, mixed-up sources.

  So "the clearer, the more it points home" is both the rule and something
  you can see.
- **Mistakes:** a wrong key flashes the echo and costs a little clarity on
  it, but keeps the lock. Backspace drops the lock.
- **Length:** short early (2-4 words), longer later. The very last echo,
  arriving home, is perfectly clear.

## Typing as a skill curve

Enemy fleets don't carry words; only **power-ups** and **echoes** do.
- **Power-up words follow a typing-tutor curve:**
  - Early sectors use home-row words ("lads", "flask").
  - Then the top row ("quiet", "power").
  - Then the bottom row ("zinc", "beam").
  - Then the whole board.

  The player learns the keyboard without being told.
- **Echoes stay real quotations** and are free text, shorter and simpler
  early on.
- **First-letter rule (ZType):** no two live typing targets on screen share
  a first letter, so one key always names one target.

## Combat

- **Ship:** moves freely in the field, with a small hitbox (visibly smaller
  than the sprite).
- **Fire:** Space fires the main gun forward. Power-ups upgrade it.
- **Getting hit:** a shield bar absorbs hits (a bullet takes a quarter, a
  ram or a beam half, a wall scrape a tenth). When it's empty the next hit
  costs a life. You start with 3 lives and respawn in place, with brief
  invulnerability. The shield recharges at every jump *(default)*. Extra
  lives come at 30,000 points and every 60,000 after, up to 5 *(default)*.
- **Scoring:** kills in quick succession (within 2.5 s) build a chain;
  every five links add one to the multiplier, up to ×8. Any hit breaks it.
- **The war:** two sides, Amber and Jade, each with its own
  colours. Ships fire at the player or at the other side; a side never hurts
  its own. Enemy fire has one red and nothing else uses it, and it is drawn
  over everything, words included.
- **Enemies:**

  | Ship | From sector | What it does |
  |---|---|---|
  | Scout | 1 | snaking lines, occasional shots |
  | Gunship | 1 | holds on the right and fires aimed shots |
  | Interceptor | 1 | lines up on your row, flashing (the tell), then dashes |
  | Mine | 2 | drifts with the tunnel; destroyed by anyone, bursts into eight shards |
  | Lancer | 2 | a dotted warning line along its row, then a beam |
  | Crawler | 2 (where there are walls) | lines of two to four clinging to the ceiling or floor, crawling over the spires, firing aimed shots |
  | Jammer | 2 | never fires; while it's on screen every echo garbles more; shoot it down |
  | Cruiser | 2 | heavy: holds the right in a slow sweep; fires both turrets at once, then a fan from its prow, turn about; 16 hits; once a sector, twice from sector 4 |
  | Carrier | 3 | capital ship: crosses slowly, fires fans, launches scouts |
  | Dreadnought | 4 (not in boss sectors) | a battleship a third of the tunnel long: crosses in about 22 s; its six turrets ripple aimed fire down the hull, then a warned beam from its prow; 48 hits; a bomb takes 20 off it; sunk, it leaves two power-ups and a shield cell |
  | Flagship | 3, 6, 9... | the boss: holds the right and sweeps up and down; rests, then a burst of three aimed shots, a barrage of seven, a warned beam along its row, two launches, round again; faster under a third of its hull |

  **Boss sectors:** every third sector a fleet's flagship arrives 26 s in,
  with a bar across the top showing what's left of it. While it lives no
  other waves come, the pace holds steady, and the gates wait; it falls,
  leaving three power-ups and two shield cells, and the gates open three
  seconds later. 80 hits for the first, 30 more for each after. A bomb
  takes 20 off it, a ram hurts you and not it.

  **Further on the war gets harder:** each sector runs a little faster than
  the last; the fleets send **veterans** (steel-plated, half again as many
  hits, firing sooner, leading their shots a little) from sector 2 and
  **elites** (dark hulls with a hot glint, twice the hits, gunships firing
  fans, aiming where you're going) from sector 4; waves grow; enemy fire
  flies faster; and the fleets shoot at you more and at each other less.
  Seasoned ships pay half as much again in points (elites double), but
  drop no more than line ships: power-ups are what carry you through. The
  probe (`probe_survival_per_sector`, 120 seeds, a pilot that weaves, looks
  ahead for spires, and claims nothing but what it flies into): 183 s in
  sector 1, 89 s in 2, 65 s in 3, 39 s in 5.

  **Shields:** from sector 2 some ships carry a shield, a ring of Braille
  dots round the hull that draws itself on as the ship arrives. It soaks up
  every shot, from you or the other side, until it is shot away (it thins
  out as it weakens, and glints white when hit); only then does the hull
  take damage. A bomb strips a shield but leaves the ship inside. Who has
  one: cruisers, dreadnoughts and carriers always, elites always, veterans
  two times in five, and from sector 3 a growing share of line gunships,
  lancers and jammers. A shield holds half the ship's hits (two at least),
  a tenth more each sector after the second. Flagships come shielded from
  the second one on (20 more each time).

  **A flagship's parts:** its prow lance (the beam), its gun ports (the
  bursts and the barrage), its hangar (the launches) and its engines (the
  sweep up and down the tunnel) can each be shot off. A part takes the hits
  that land on it (a sixth of the flagship's, eight at least) instead of
  the hull; it flashes white when hit and blinks red when nearly gone. Shot
  off, it is charred metal with embers, smoking; that attack stops (without
  its engines the flagship barely moves), the hull loses a tenth of its
  hits, and a capsule drops, for 1000 points. The boss bar shows a diamond
  for each part still working. With every weapon gone the hull only fires a
  plain shot now and then.

  **Clearing the air:** sinking a big ship (carrier, cruiser, dreadnought,
  flagship) breaks every enemy shot in the air into sparks: 10 points each,
  and a hundredth of a shield each, a fifth of the bar at most.

  **Wall crawlers** (from sector 2, only where there are walls): small
  legged things in lines of two to four, clinging to the ceiling or the
  floor and crawling along it a little faster than the tunnel, up and over
  the spires. Two hits each; they fire an aimed shot every few seconds.

  **The big ships** (carrier, cruiser, dreadnought, flagship) can't be
  rammed: their hulls are solid. Flying into one costs a ram's worth of
  shield and shoves you out to the nearer open side. Once hit, a line of
  dots over the hull shows what's left of it, going red as it empties.
  Never two at once. Measured with the autopilot in sector 4 (40 seeds): a
  cruiser costs no more than the traffic around it; a dreadnought makes
  its 22 s about 1.7 times as dangerous, and it sinks one in seven.
- **Tunnel walls:** from sector 2 the tunnel has walls of rock, ice or the
  war's wreckage, rough at the edge, reaching in up to a tenth of the field
  in sector 2 and 1.5% more each sector, 18% at most, so the passage
  narrows as you go. From sector 4 about one sector in five is open space
  with no walls at all, a breather. Scraping a wall costs a little shield
  and pushes you off. Rock stops shots, everyone's.
- **Spires:** from sector 2 the walls reach in too: lumpy, lopsided
  stalactites and stalagmites in rock, clusters of icicles in ice, broken
  girders in the wreckage. Each keeps its shape as it scrolls past (it is
  built on the tunnel's own pixel grid). Each 64-dot stretch of tunnel may
  hold one, from the top or the bottom; 35% of stretches in sector 2, 8%
  more each sector up to 70%. A spire reaches out past the wall by a fifth
  of the field at first, 28% at most; beside one there is always more than
  a third of the field open. Flying into the side of a spire pushes you
  back along the tunnel (never out to its tip), at a scrape's cost.
- **Drops:** ships you shoot down sometimes leave a power-up (a pulsing
  diamond) or a shield cell (a small cyan cross: one segment of the ten
  back), collected by flying into them. Bigger ships leave more; a carrier
  always leaves both. *(Rates tuned by probe, still to playtest.)*
- **Fighting for power-ups:** the more you carry, the less comes. Each
  weapon power-up held (a level counting once) makes pods come 45% more
  slowly and kills 70% less likely to leave one. Pods are caught in the
  crossfire: anyone's shot cracks them, and a pod shot apart is lost.
  Veteran and elite ships take any power-up they fly over, including the
  one just knocked off your ship.
- **The armory:** ships you shoot down leave amber capsules (a scout one
  time in thirty, a jammer three in ten, a cruiser or carrier one, a
  dreadnought two, a flagship three, and one for every part shot off it;
  fewer the more you carry). You hold up to eight, shown on the armory's
  border. Under every power-up's picture in the panel is the word that buys
  it and its price: fork (spread) 2, rush (rapid) 2, wall (shield) 3, nova
  (bomb) 2, duo (drone) 3, slow 2, beam (laser) 4, hunt (missiles) 4, pull
  (magnet) 2, one more for every three power-ups held. Words you can afford
  glow; type one to buy it. Echoes and pods have first claim on a letter,
  and new pods never start with a letter the armory could sell.
  Measured with the autopilot (it types, claims, catches and shops; 30
  seeds, five minutes from sector 1): it carries 3.9 on average (5.2 before
  the fight for power-ups, 3.1 with it but no armory), holds four after
  about two minutes, and loses 0.20 lives a minute.
- **The drive:** the more you carry, the faster it all goes. The drive
  follows what's held (eight weapon power-ups for the full drive), easing
  in and out at about a third a second; at full drive the tunnel runs half
  as fast again (and the waves come and the gates arrive that much sooner)
  and the war's ships and their fire move 35% quicker.
- **Power-ups:** spread shot (three shots, then five), rapid fire, a
  shield refill with a barrier (below), smart bombs (Enter; up to three), escort drones (one above,
  then one below), slow time, laser (heavy bolts that fly on through a
  kill), homing missiles (a pair from the wings while firing) and a magnet
  (drops fly to the ship). The ship wears what it carries: swept wings,
  twin barrels, a long laser nose, missile racks, magnet horns.
- **Barrier:** a shield power-up raises a barrier round the ship for six
  seconds: a ring of Braille dots that draws itself round dot by dot, then
  holds, and blinks all over for its last second and a half before it goes.
  Nothing gets through while it lasts.
- **Wear:** every 0.35 of a shield's damage (a bullet and a half, or a
  ram) knocks the newest weapon power-up loose, and so does a lost life. It tumbles off ahead and drifts
  back with the tunnel: fly into it to catch it again.
- **Pace:** the tunnel cruises, rushes (stars and walls race, the war comes
  faster and thicker, the gates come sooner) and drifts slow, in stretches
  of several seconds.
- **Rift maws** (from sector 2, most sectors, once): a creature of neither
  side whose pull drags the ship toward its core. Swallowed, space folds:
  the ship is flung about twelve seconds ahead along the sector, safe while
  it lasts, past part of the war but with less time before the gates. Ten
  hits (or a bomb) kill it.
- **End-of-sector docking** *(later)*: a portal approach that re-arms you if
  you hit it cleanly.
- **End of a run:** a summary of score and best, sectors and detours, kills
  and best chain, echoes and pods decoded, typing accuracy, and time. The
  best score is kept between runs.

## Levels

Ace is the war as tuned, for two people: one flies on a gamepad while the
other types. Alone, typing an echo means taking your hands off the arrows,
and an ace's war kills a still ship in under a minute. So there are two
easier levels for one person, chosen on a card after the controls and
remembered between runs (`src/game/level.rs`):

| | cadet | pilot | ace |
|---|---|---|---|
| war speed while typing | 0.3 | 0.55 | 1 |
| time between waves | 1.5x | 1.2x | 1x |
| waves sized and seasoned as | 3 sectors back | 1 back | the sector |
| time between enemy shots | 1.8x | 1.35x | 1x |
| enemy shot speed | 0.7x | 0.85x | 1x |
| damage taken | 0.6x | 0.8x | 1x |
| lives | 5 | 4 | 3 |
| shield recharge, after 4 s untouched | 1.5% a second | 0.7% a second | none |
| other power-ups turned shields | 30% | 15% | none |

The war slows for 1.6 s after each letter typed (a miss doesn't count),
easing back to full speed over the last half second. What comes (the kinds
of enemy, big ships, flagships) is still the sector's; only how many, how
seasoned and how fierce changes. An empty shield doesn't recharge: the
next hit still costs a life.

Measured (`level_probe`: one person alone, flying 5 s and then typing 4 s
with hands off the arrows, still firing; seconds survived, capped at 300):

| | sector 1 | 2 | 3 | 5 |
|---|---|---|---|---|
| cadet | 300 | 287 | 288 | 230 |
| pilot | 207 | 150 | 141 | 68 |
| ace | 46 | 45 | 40 | 32 |

## The route home

- **Shape:** a route graph that branches and rejoins, always moving forward.
  There are several equally short ways home.
- **Length:** the shortest route is about 8 sectors *(default, tune by
  playtest)*. Each false portal adds 1-2 detour sectors.
- **Sector names:** each sector has a four-letter name shown on the map,
  which doubles as a password to resume.
- **The first fork sets the difficulty:** an easier or a harder way home.
- **Secret** *(later)*: a hidden portal whose echo leaks through a tunnel
  wall. It leads to a blank-named sector, holding hidden credits, that loops
  back.

## Intro scene (the tutorial)

**Opening passage, Metroid-style:** before the cockpit, an old-school story
crawl in the manner of the NES Metroid intro. The story text (the war, the
surge, the ship thrown off course) types itself out letter by letter on a
dark starfield, with a small typewriter tick. Any key skips it. Then the
cockpit scene below begins.

1. Dark cockpit, static. The receiver is broken.
2. The player types short repair commands (`reboot`, `tune`, `scan`), which
   is gentle first typing.
3. The first echo arrives, very garbled, then flickers clear: *The Eagle has
   landed.* The player types it, and it locks in clear.
4. A direction lights up, and the first turn swings the field round. The
   game begins.

## Arrival home

The last echo is fully clear and steady: Gene Cernan's "we leave as we
came" (Apollo 17, 1972). Quiet, no music (a nod to Zendocon's silent finale).
Credits.

## Screen layout and look

- **The play area** sits in the middle. Around it is **Crush-style chrome**:
  - The KAIKU wordmark with a gradient.
  - `╱` hatching fields.
  - Rounded borders.
  - A HUD with shield, lives, bombs and score.
  - **A bottom panel:** the receiver (longer echoes and ship-to-ship
    messages are decoded there) and the power-up illustrations, dim until
    you own them.
  - A small route indicator.
- **ASCII** for text: echoes, power-up words, the HUD.
- **Half-blocks** for ships, enemies and tunnel walls.
- **Braille** for bullets, particles, the starfield and the turn animation.
- **Every visual means something** *(principle carried from earlier
  thinking)*: tunnel colour shows the sector, garble shows clarity, and HUD
  shimmer shows danger.

## Not in v1

Foreign languages, the translation bonus, online scores, sound and music
(maybe later), gamepad, and the secret sector.
