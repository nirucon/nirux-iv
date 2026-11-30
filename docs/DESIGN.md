# NIRUX IV - THE FIREWALL (design)

**Status:** complete in 0.1.0: the prologue, five zones of seven walls
with their guardians, the briefings, the ending and the credits.

The design of the fourth NIRUX game: a paddle and ball game in the spirit
of the 1980s brick-breaking games, set in the NIRUX world and drawn in the
same sixteen C64 colours. Only the genre and its feel are borrowed. The
story, the walls, the bricks, the guardians, the power-ups (small diamond
icons, never lettered capsules), the art and the music are this game's
own. The canon in [LORE.md](LORE.md) applies.

## The story

At the end of NIRUX III the Static fell back into the noise outside
everything. But the Static fills what is empty: at the very edge of the
world it builds walls of noise that creep in towards the sectors. Its
siege of the Firewall, the outer wall of the Core's world, is this game.

ECHO is whole and, for the first time, NIRUX's partner. The ball is her
signal, a pulse of green light; the paddle is NIRUX's shield, the visor's
light drawn out into a beam, with the small NIRUX (`Tiny::Hold`) holding
it over the helmet. Losing the signal burns a piece of the scarf.

ECHO briefs in green, the Static speaks in red and in the plural ("we fill
what is empty"), the Reaper speaks once, in grey, in the Undercroft, where
it lends NIRUX its edge: the scythe. The call (`d5 a5 d6 | f6 d6 bb5`)
opens the title, is "The Call" when the Static falls, and is whole in the
ending.

## Structure (owner decisions)

- Five zones of seven walls each, 35 walls, and a guardian at the end of
  each zone, then the ending.
- The zones reuse the world's places: the Outer Rim, the Glass Dunes, the
  Undercroft, Deep Storage, then the Edge, where the Static itself waits.
  Each has its own palette, frame, background and song.
- Variety: every wall differs in shape and brick mix, with moving parts
  and gimmicks that come in one by one, and weapons now and then.
- No editor.

## Choices made while building it

Where the brief left things open, these are the choices, made for the
best game:

- **The picture.** The field is 240 pixels wide (fifteen 16x8 cells) with
  a 64 pixel panel at the right, as the old games did: the score, the
  scarf, the power-up timers, the weapon's meter, the guardian's health
  and ECHO's signal line (a green wave that goes flat and red when the
  signal is lost).
- **The shield.** NIRUX stands under the beam, holding it up with both
  arms; the beam is the shield's top. Where the signal lands decides its
  angle: straight up in the middle, 60 degrees at the ends. The signal is
  never flatter than about 25 degrees from the horizontal.
- **The speed.** The signal starts at 2.0, 2.3 or 2.6 pixels a frame
  (Easy, Normal, Hard, a little more in later zones) and speeds up by a
  hundredth with every brick, up to 3.7, 4.3 or 4.9. Losing it slows it
  down again. Effects can take it to at most 6.5.
- **Anti-stall.** After eight seconds without breaking anything the signal
  is turned 10 to 20 degrees every second and a half; after sixteen it is
  steered at a brick it can see at a fair angle (or at an opening that
  leads to one). The guardians count as progress when hurt.
- **What a guardian throws** does not take a life. It slows the shield to
  a third for half a second or so, which can cost the signal. This keeps
  the guardians fair with the mouse and still dangerous.
- **Locks** only break to weapons and are never needed to bring a wall
  down; they guard what is behind them. Walls with locks have weapon
  carriers (`!`).
- **Static seeds** regrow red noise only where bricks were (or right next
  to the seed), never in the open lanes, and never on top of the signal.
- **Sinking walls** stop well above the shield: the pressure is the time,
  not a sudden death.
- **Drops.** About one brick in ten drops something (more on Easy, fewer
  on Hard), at most three falling at a time. Daemons are rarer on Easy and
  more common on Hard; fog only from the dunes on. Carriers (`?` and `!`)
  always drop a power-up or a weapon. The beam can drop from the third
  wall, the pulse in the dunes, the homing bits in the Undercroft, and
  the scythe from the Reaper's own field, where its carrier always holds
  it.
- **Weapons.** One at a time; a new one replaces the old. The beam fires
  twin shots (24 pairs), the pulse charges while fire is held and cuts a
  whole column when full (6), the homing bits find the nearest brick or
  the guardian's weak point (10 volleys of three), and the scythe sweeps
  up through everything in its path (3). Losing the signal loses the
  weapon and the timers.
- **Controls.** The mouse is primary. While a wall is played the pointer
  is grabbed and only its relative motion counts, from XInput2 raw motion
  (no acceleration) or, without it, from the core pointer warped back to
  the middle. Both mouse buttons launch and fire (the right one is the
  weapon button in the help). Menus take the wheel and clicks. The
  keyboard accelerates from 2 to 7 pixels a frame; the stick is analog
  with a quadratic curve.
- **Aiming.** A signal waiting on the shield (at the start of a life, or
  caught with Echo hold) rolls along the beam against the shield's
  motion, and a dotted line shows the launch. Where it sits decides the
  angle, as with a bounce. It goes by itself after five seconds (three
  with Echo hold).
- **Cron bells** quicken the signal (Cron, Storm Wall), slow it
  (Blackout, a kind bell in the dark) or shift every row a cell, each
  row the other way (Bell Tower, Midnight, The Last Wall).
- **Continue.** Game over offers to continue from the first wall of the
  zone with a whole scarf and the score from zero.
- **The final moment.** When the Static falls the music changes to "The
  Call", ECHO says "now we are whole", and the game holds the moment
  before the ending.

## The zones and walls

| Wall | Name | New |
| --- | --- | --- |
| 1 | First Light | plain noise |
| 2 | The Rim | hardened noise |
| 3 | Breach | firewall stones, carriers |
| 4 | Signal Gaps | bit bricks, three-touch noise |
| 5 | Chain | explosive packets |
| 6 | Drift | moving rows |
| 7 | First Seed | the static seed |
| G1 | The Breacher | the first guardian |
| 8 | Dune Wind | wind |
| 9 | Glasswork | glass panes |
| 10 | Mirage | mirrors |
| 11 | Slopes | deflectors |
| 12 | Forks in the Sand | forks |
| 13 | Sandstorm | wind and moving rows |
| 14 | Hourglass | all of the dunes |
| G2 | The Sandglass | |
| 15 | Visor Light | darkness, lamps |
| 16 | Cron | the tempo bell |
| 17 | Locked Crypt | locks and weapons |
| 18 | Bell Tower | the shifting bell |
| 19 | Grave Rows | moving rows in the dark |
| 20 | Reapers Field | the Reaper and the scythe |
| 21 | Midnight | dark, seeds and bells |
| G3 | The Bell Daemon | |
| 22 | Pipes | portals |
| 23 | Memory Banks | hard banks of bits |
| 24 | Sinking | the wall comes down |
| 25 | Forkbomb Field | forks and packets |
| 26 | Pipework | sealed banks, only the pipes reach in |
| 27 | Roots | seeds in a sinking wall |
| 28 | Core Dump | everything in the dark |
| G4 | The Forkbomb | |
| 29 | Beyond the Firewall | outside the wall |
| 30 | We Fill | seeds everywhere |
| 31 | Tide | sinking and drifting |
| 32 | Teeth | deflectors, stones and glass |
| 33 | Blackout | dark seeds |
| 34 | Storm Wall | wind, bells and pipes |
| 35 | The Last Wall | everything |
| G5 | The Static | the end |

## The guardians

| Guardian | Body and weak point | Phases and attacks |
| --- | --- | --- |
| The Breacher | an iron ram sliding along the top; the glowing core under the hull | bolts of noise, then three at a time; rows of noise laid under itself |
| The Sandglass | an hourglass; only the lit bulb, and it turns over | glass shards; from half health, panes of glass in the open rows |
| The Bell Daemon | a bell swinging from the roof; the clapper | every hit tolls and shifts the rows; small daemons that reverse the controls; faster swings |
| The Forkbomb | a round bomb; anywhere | splits into two, then four, all bouncing; forked sparks |
| The Static | a wall of noise along the top; the eye, only when open | a regrowing shield of noise; beams aimed at the shield (with a warning); then it comes down and noise rains |

Health is in thirds: at two thirds and at one third a guardian changes its
ways and the Static has something to say.

## Testing

The simulation (`src/game/sim.rs`, `boss.rs`) never reads the clock, the
screen or the sound: a `World` is stepped from a `Ctl` (shield motion,
fire held, fire pressed), so every run replays. The autoplay
(`src/game/bot.rs`) predicts where the signal comes down, places the
shield so the bounce aims at a brick it can see (or a portal, or an
opening that leads to one), takes good power-ups when there is time,
keeps out from under what guardians throw, and fires its weapons. It
clears every wall and guardian on every difficulty in a few seconds of
computer time, which is the proof that every stage can be cleared.
