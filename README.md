# NIRUX IV - THE FIREWALL

The fourth NIRUX game: an original Commodore 64 style paddle and ball game
for the NIRUX desktop. The Static builds walls of noise at the edge of the
world and lays siege to the Firewall. ECHO is the signal, a pulse of green
light; NIRUX is the shield, the visor's light drawn out into a beam. Five
zones of seven walls, a guardian at the end of each, sixteen C64 colours,
raster bars, and a soundtrack played live by a SID-style synthesiser
written for the games.

**Status: the whole game, 35 walls and 5 guardians (0.1.0)** · Part of the [NIRUX](https://github.com/nirucon/nirux) suite · [MIT License](LICENSE)

![NIRUX IV title screen](docs/screenshots/title.png)

![The first wall](docs/screenshots/wall1.png)

More screenshots: [the prologue](docs/screenshots/story.png),
[a zone briefing](docs/screenshots/briefing.png),
[the power-ups](docs/screenshots/legend.png),
[moving rows](docs/screenshots/drift.png),
[glass in the dunes](docs/screenshots/glass.png),
[a dark wall](docs/screenshots/dark.png),
[the bell tower](docs/screenshots/bells.png),
[the pipes](docs/screenshots/pipes.png),
[the last wall](docs/screenshots/last-wall.png),
[the Breacher](docs/screenshots/breacher.png),
[the Sandglass](docs/screenshots/sandglass.png),
[the Bell Daemon](docs/screenshots/bell-daemon.png),
[the Forkbomb](docs/screenshots/forkbomb.png),
[the Static](docs/screenshots/static.png),
[a wall down](docs/screenshots/clear.png),
[the ending](docs/screenshots/ending.png).

## The story

ECHO is whole again. The Static fell back into the noise outside
everything, and the guardian rested. But the Static fills what is empty.
At the very edge of the world it builds walls of noise, and the walls
creep in towards the sectors. They close on the Firewall, the outer wall
of the Core's world.

For the first time ECHO can help. She is the signal; NIRUX holds the
shield. Every time the signal is lost, a piece of NIRUX's scarf burns.
The siege runs from the Outer Rim over the Glass Dunes, down into the
Undercroft and Deep Storage, and out to the Edge, where the Static itself
waits. The Reaper walks the Undercroft once more and lends its edge.

If you have beaten an earlier NIRUX game on this computer, NIRUX IV
welcomes you back with an extra piece of scarf.

The canon for the hero, the world and the music is
[docs/LORE.md](docs/LORE.md), shared with the first three games. The
design and the choices behind it are in [docs/DESIGN.md](docs/DESIGN.md).

## How it plays

Steer the shield under ECHO's signal and send it into the walls of noise.
Where it lands on the shield decides where it goes: the middle sends it
straight up, the ends at a steep angle. While the signal waits on the
shield it rolls along it as the shield moves, and a dotted line shows
where it will go when you let it go. Break every brick that can break
to bring a wall down. The signal speeds up as the bricks fall.

- **The scarf is your life.** Every signal lost burns a piece of it, on
  NIRUX and in the panel. A new piece every 25000 points, and sometimes a
  scarf falls from the wall.
- **Combos:** bricks broken without the signal touching the shield count
  up and multiply the points.
- **Continue:** when the scarf is gone you may go on from the first wall
  of the zone, with the score from zero. Every zone you reach stays open
  in **Zone select**.

### The zones

| Zone | Walls | What comes in |
| --- | --- | --- |
| 1 The Outer Rim | 1 to 7 | noise, hardened noise, firewall stones, bits, explosive packets, moving rows, the first static seed |
| 2 Glass Dunes | 8 to 14 | wind, glass panes, mirrors, deflectors, forks, a sandstorm |
| 3 The Undercroft | 15 to 21 | dark walls and the visor's light, cron bells, locks, the Reaper's scythe |
| 4 Deep Storage | 22 to 28 | portals through the pipes, memory banks, walls that sink, seeds taking root |
| 5 The Edge | 29 to 35 | everything at once, then the Static |

### Bricks

- **Noise** breaks at one touch. **Hardened noise** takes two or three
  and cracks as it goes.
- **Firewall stones** never break; the signal bounces off them.
- **Static seeds** regrow red noise into the cells around them every few
  seconds until they are broken.
- **Forks** split into two halves, each needing a touch.
- **Explosive packets** clear everything around them and set off others.
- **Mirrors** send the signal straight back the way it came.
- **Deflectors** never break and bend the signal as it bounces.
- **Bit bricks** drop bits to catch on the shield for points.
- **Locks** only break to a weapon.
- **Portals** carry the signal to their partner.
- **Cron bells** ring when hit: some quicken the signal for a while, one
  slows it, some shift every row a cell.
- **Glass** lets the signal through, bends it and shatters.
- **Lamps** stay lit in the dark walls.

The zones bring their own weather: **wind** in the dunes bends the signal
(the sand shows which way it blows), **dark walls** show only the signal,
the lamps and the visor's cone of light above the shield, rows **drift**
from side to side, and some walls **sink** row by row towards the shield.

### Power-ups and weapons

Broken bricks sometimes drop a diamond, the Core's mark. Catch it on the
shield. Green diamonds help, yellow ones are weapons, and the red ones
with horns are daemons to keep away from. The panel shows how long each
one lasts.

| Icon | Name | What it does |
| --- | --- | --- |
| three lines meeting | Fork | every signal becomes three |
| a cup | Echo hold | the shield catches the signal; aim, then click to let it go |
| arrows out | Wide shield | a wider shield |
| a clock | Slow clock | a slower signal |
| an arrow through a bar | Pierce | the signal goes through bricks |
| a big dot | Heavy signal | a bigger signal that hits twice as hard |
| a magnet | Magnet | power-ups and bits drift onto the shield |
| a line with a peak | Shield floor | a safety net that saves the signal once |
| a red scarf | Scarf | an extra life |
| a cross (horns) | Shrink | a narrower shield |
| two arrows (horns) | Reverse | the controls turn round |
| a bolt (horns) | Fast signal | a faster signal |
| a cloud (horns) | Fog | darkness for a while |
| two lines | Visor beam | twin shots from the shield's ends |
| rings | Pulse | hold fire to charge; a full charge cuts a whole column |
| a curved arrow | Homing bits | three bits that find the nearest brick |
| a crescent | Scythe | the Reaper's edge sweeps up through everything |

Weapons come now and then, with a meter in the panel for the shots left.
The beam comes from the third wall, the pulse in the dunes, the homing
bits and the scythe in the Undercroft.

### The guardians

- **The Breacher** rams the Firewall from outside. Its core glows under
  the hull; it drops bolts of noise and lays rows of noise under itself.
- **The Sandglass** turns over and over. Only the lit bulb can be hurt;
  it throws glass shards and sets panes of glass.
- **The Bell Daemon** swings from the roof. Strike its clapper from
  below: every hit tolls and shifts the rows. Its small daemons turn the
  controls round if they reach the shield.
- **The Forkbomb** splits when it breaks: one, then two, then four, all
  bouncing round the field.
- **The Static** is a wall of noise with one eye that opens and shuts. It
  regrows a shield of noise, fires beams at the shield, and then comes
  down.

What a guardian throws does not take a life, but a struck shield is slow
for a moment, which may cost the signal.

Easy, Normal and Hard change the signal's speed, the scarf, how hard the
noise is, how fast the seeds grow, how often daemons fall and how hard
the guardians fight.

## Controls

| Action | Mouse | Keyboard | Gamepad |
| --- | --- | --- | --- |
| Steer the shield | move | arrows or A and D | left stick (analog) or D-pad |
| Let ECHO go | left or right button | Space, Ctrl, X, Z, J or K | A, B, X or Y |
| Fire a weapon | right (or left) button | Space or Ctrl | A, B, X or Y |
| Charge a pulse | hold, then let go | hold, then let go | hold, then let go |
| Pause | | Esc or P | Start |
| Back | right button in the menus | Esc | Select |
| Menus | wheel, click | arrows, Enter | D-pad, A |
| Fullscreen, mute | | F11, M | |

The mouse is the way to play. While a wall is played the game holds the
pointer and reads only how far it moves: XInput2 raw motion when the X
server has it (no pointer acceleration), otherwise the pointer is warped
back to the middle of the window. Pausing, a menu or leaving the window
lets the pointer go. **Mouse** in Options sets the sensitivity (1 to 10).
The keyboard speeds up the longer a key is held. PS3, PS4 and PS5, Xbox,
8BitDo and ordinary USB pads work through the kernel's input devices and
can be plugged in at any time.

## The soundtrack

| Song | Where |
| --- | --- |
| The Firewall | the title theme, D minor, with the hero's call |
| Siege | the prologue, A minor |
| Outer Rim | zone 1, E minor, pumping |
| Glass Dunes | zone 2, A with the flat second, swaying |
| Cron Crypt | zone 3, C minor, bells in the dark |
| Pipes and Banks | zone 4, F sharp minor, busy |
| The Edge | zone 5, D minor, fierce, the call in the noise |
| Guardian | every guardian, B minor |
| Wall Down | a wall cleared |
| Signal Lost | game over |
| The Call | the moment the Static falls |
| The Firewall Holds | the ending, the call in D major, a march for the credits |

`nirux-iv --render-wav SONG FILE` writes any of them to a WAV file
(`--list-songs` lists the names).

## Install

NIRUX installs the prebuilt bundle from the GitHub release
(`nirux-iv-VERSION-x86_64-linux.tar.gz`, checked against the SHA-256 that
NIRUX pins): no cargo and no build, a few seconds. To install a
downloaded bundle yourself, unpack it and run
`./install.sh --prebuilt .` in its folder. The steps below build from
source.

Every release also publishes the program, its desktop entry and icon as separate
assets, a `nirux-app` file that tells NIRUX what each one is, and
`SHA256SUMS` over all assets. Newer NIRUX versions install these into a
program generation and update them with small deltas; the bundle stays for
older ones.

On NIRUX, once it is an extra:

```sh
nirux extras install nirux-iv
```

From this repository: `./install.sh` builds it with cargo (it offers to
install cargo when it is missing) and installs `nirux-iv`, a desktop
entry and an icon in `~/.local`. `./uninstall.sh` removes them again
(`--purge` also removes the settings, the progress and the high scores).

It needs X11 and nothing else; sound goes through `pw-cat`, `pacat` or
`aplay`.

## Command line

```text
nirux-iv                   play (fullscreen unless the settings say otherwise)
nirux-iv --windowed        play in a window
nirux-iv --zone N          start a game at zone N (1 to 5)
nirux-iv --wall N          start a game at wall N (1 to 35)
nirux-iv --guardian N      start a game at zone N's guardian
nirux-iv --demo            start in the attract mode
nirux-iv --selftest        let the autoplay clear every wall and guardian on
                           every difficulty, without a window or sound, and
                           check the menus, the sounds and the music
nirux-iv --snap SCREEN FRAMES FILE.ppm
                           write a picture of a screen without a window
                           (see --help for the screens)
nirux-iv --render-wav SONG FILE [SECONDS]
nirux-iv --list-songs
nirux-iv --version
```

## Files

- Settings: `~/.config/nirux-iv/config.toml` (fullscreen, CRT lines, music
  and effect volume, echo, difficulty, mouse sensitivity, the sound
  command).
- Progress and high scores: `~/.local/share/nirux-iv/save.toml`.
- It reads the `save.toml` of `nirux-iii`, `nirux-ii` and `nirux-thegame`
  only to see whether an earlier game has been beaten.

## Development

```sh
cargo fmt --all -- --check
cargo clippy --release --all-targets -- -D warnings
cargo test --release
sh tests/xvfb.sh target/release/nirux-iv 99
```

The simulation is deterministic and runs at a fixed 60 steps a second,
apart from the drawing, so the tests can play it. They check the rules one
by one: the signal never passes through a brick at any speed or angle (it
moves in sub-steps of at most a pixel, x then y), the shield's angles, the
least angle, the anti-stall, every kind of brick, every power-up and
weapon, the guardians' weak points and phases, and that a run replays
exactly. The walls are checked for reach (every brick to break can be
reached, through the portals too). The **autoplay**, a bot that plays like
a person with a mouse, clears all 35 walls and 5 guardians on Easy, Normal
and Hard within eight minutes each (`--selftest`, part of `cargo test`).
Every screen is pictured, and the songs and sounds are rendered.
`tests/xvfb.sh` runs the game in a private Xvfb with a temporary home and
the sound going to a file: it plays a wall with the mouse (raw motion and
the warp fallback), the keyboard, pause and quit.

The walls are plain text in `assets/walls.txt` (the format is at the top
of `src/game/walls.rs`). `tools/screenshots.sh` writes the screenshots.
The engine (window, scaling, synthesiser, gamepads) is copied from NIRUX
III, and `src/hero.rs` is the hero's canon. The code has two dependencies:
`x11rb` and `libc`.

Resource use, measured in Xvfb at 1920x1080 fullscreen (the picture
scaled five times on the CPU and sent with MIT-SHM): about 7 percent of
one core while a wall is played, and about 10 MB resident memory.

## License

MIT. See [LICENSE](LICENSE).
