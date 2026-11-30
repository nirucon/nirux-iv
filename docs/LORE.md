# NIRUX: the canon

This is the story bible for NIRUX and every game after it. The same file
lives in the repository of every NIRUX game. Sequels follow
it so the hero, the world and the music stay the same from game to game.
Change it only on purpose, and change the games with it.

## The hero: NIRUX

NIRUX is the guardian the Core built and kept asleep inside itself, made
for one day only: the day the Core would fall. When NULL took the Core,
the Core spent its last power to wake NIRUX and throw it to the Outer Rim.

- **No face and no voice.** NIRUX never speaks and is never seen without
  the helmet. Other characters speak to NIRUX; the player is NIRUX.
- **No name but one.** Nobody knows who or what is inside the suit. Never
  answer that.
- **Epic, not jokey.** The tone is that of a 1980s game box: serious, a
  little mysterious, few words.

### How NIRUX looks

The silhouette must read at every size, from a few pixels on foot to a
full screen portrait.

| Part | Look | C64 colours |
| --- | --- | --- |
| Helmet | a pale dome with a ridge over the crown and a jaw guard | dark grey, grey, light grey, white |
| Visor | a dark plate with a wide, shallow chevron slit pointing down; the slit glows when NIRUX is awake | black plate, green halo, light green slit, a white glint sweeping across |
| Suit | blue armour, round shoulder guards in two plates with lit rims, a V collar | black, blue, light blue, cyan |
| Chest | a small diamond light: the Core's mark. It glows with the visor | light green, white centre |
| Scarf | red, wrapped round the neck, its forked end flying in the wind | brown, red, light red |

Rules: the visor is dark only when NIRUX sleeps or is gone. The scarf is
always there. Nothing else is added to the silhouette without changing
this file.

The code is `src/hero.rs`: `hero::portrait` draws the portrait at any size,
`hero::topdown` draws NIRUX on foot seen from above (NIRUX),
`hero::side` draws NIRUX from the side (NIRUX II), `hero::tiny` draws
NIRUX from the side at the size of one tile, outlined (NIRUX III), and
its pose `Tiny::Hold` has NIRUX holding the shield over the helmet with
both arms (NIRUX IV). A sequel copies the file and only adds to it.

### What the canon gives the games

- **The scarf is the life.** In NIRUX II every hit burns a piece of the
  scarf, and it is drawn that long on the hero. Shrines and threads mend
  it. In NIRUX III every life lost burns a piece of it. In NIRUX IV a
  piece burns every time ECHO's signal is lost.
- **The visor sees.** The visor's light is a lamp in NIRUX II: it shows
  hidden ledges and holds ghosts still. In the dark chambers of NIRUX III
  it is the only light there is. In NIRUX IV its light is drawn out into
  the shield, and in the dark walls it lights a cone above it.
- **The chest diamond is the Core's mark.** Shrines in the Undercroft carry
  it, which is how NIRUX knows them. The bits of Deep Storage hold the
  same light.

## The voice: ECHO

ECHO is the voice of the Core, the last of it that NULL could not reach.
ECHO briefs NIRUX before every sector, calm and brief, and is shown as
green text after `ECHO:`. ECHO never jokes and never says more than two
lines at a time. In the Undercroft ECHO's signal grows weaker the deeper
NIRUX goes: its lines break up with noise.

When NULL vanished at the end of NIRUX II, it tore ECHO apart. ECHO's
shards fell into Deep Storage, and ECHO fell silent. In NIRUX III every
chamber holds one shard. ECHO's briefings start as broken noise and grow
clearer with every shard NIRUX brings back, until ECHO is whole.

In NIRUX IV ECHO is whole and, for the first time, NIRUX's partner: she
is the signal, a pulse of green light, and NIRUX is the shield she comes
back to. ECHO briefs in green as before, and speaks of "us".

## The enemy: NULL

NULL came out of the Static. It is never shown whole: it appears as static
tearing the picture, as the things it takes over, and as red text. In
NIRUX it held the Core and sealed the eight sectors. When NIRUX drove it
out, NULL was not destroyed. It fled down into the dark, where the deleted
things go. In NIRUX II the Reaper took what was left of it where nothing
returns.

## The world

- **The Core** keeps the eight sectors alive: The Outer Rim, Glass Dunes,
  Iron Jungle, The Shipyards, Ice Pylons, Burning City, The Gauntlet and
  the Core itself.
- **The Static** is the noise outside everything, where NULL came from. It
  is not a someone the way NULL was: it fills what is empty. It speaks in
  red, in the plural ("we fill what is empty"). In NIRUX III it seeps into
  the void ECHO left and spreads through Deep Storage as red noise: shut
  in, it breaks into bits; grown too big, it dies into dead memory blocks.
  The last chamber is the Static itself. In NIRUX IV it builds walls of
  noise at the very edge of the world and lays siege to the Firewall.
  It sends guardians against it: the Breacher, the Sandglass, the Bell
  Daemon and the Forkbomb. The last guardian is the Static itself: a
  wall of noise with one red eye.
- **The Firewall** is the outer wall of the Core's world, beyond the
  Outer Rim. Its stones never break. Outside it lies **the Edge**, where
  there is only noise, and where the Static builds its walls. The siege
  of the Firewall is the setting of NIRUX IV: the walls creep in at the
  Outer Rim and over the Glass Dunes, seep down into the Undercroft and
  Deep Storage, and are made at the Edge.
- **The Undercroft** lies beneath the Core: the realm where deleted things
  go, old and dark. Terminated processes rise there as zombies, orphaned
  ones wander, and daemons rule. It is the setting of NIRUX II. Every night
  the **cron bells** ring and the Undercroft wakes.
- **Deep Storage** lies beneath the Undercroft: the Core's forgotten memory
  banks, where dead memory blocks lie in the dirt of ages and the bits
  still hold the Core's light. Its depths are the **Chambers of Doom**, the
  setting of NIRUX III: orphans wander there, daemons guard what they
  found, forks split, the old transcoder walls remake what falls through
  them, pipes run through the bedrock, and the cron bells ring even here.
- **The Reaper** is the old process that once cleared away the dead. It
  watches NIRUX in the Undercroft and reaps the risen dead. In the Kernel
  Crypt it walks with NIRUX ("I reap what NULL raises"), and at the end it
  takes what was left of NULL where nothing returns. It speaks in grey. In
  Deep Storage it only watches ("these chambers are not mine"). In NIRUX
  IV it walks the Undercroft again and gives NIRUX its edge: the scythe
  is one of the shield's weapons.
- **After NIRUX II:** NULL is gone, the Undercroft is quiet, and ECHO's
  voice is clear again. The guardian rests; "NIRUX will return".
- **After NIRUX III:** the last shard is home and ECHO is whole again. The
  Static falls back into the noise outside everything. The guardian rests
  once more; "NIRUX will return".
- **After NIRUX IV:** the Static falls back into the noise outside
  everything once more, its walls crumble, and the Firewall holds. ECHO
  keeps watch while the guardian rests; "NIRUX will return".

## The music

The hero's motif is the **call**: D, A, then up to the high D, followed by
a fall (`d5 a5 d6 | f6 d6 bb5` in the song notation). It is the core of
"Legend of Nirux" (the prologue) and comes back in every NIRUX game, in
the key and style of that game. In NIRUX IV it opens the title, it is
"The Call" when the Static falls, and it is whole in the ending.

## The games

| Game | Title | Status |
| --- | --- | --- |
| I | NIRUX | released: a shooter in eight sectors, the [nirux-thegame](https://github.com/nirucon/nirux-thegame) repository |
| II | NIRUX II - NIGHT OF THE DAEMONS | released: an action platformer in seven stages, the [nirux-ii](https://github.com/nirucon/nirux-ii) repository |
| III | NIRUX III - CHAMBERS OF DOOM | released: a digging and falling-block puzzle game in ten chambers with a chamber editor, the [nirux-iii](https://github.com/nirucon/nirux-iii) repository |
| IV | NIRUX IV - THE FIREWALL | a paddle and ball game in five zones of seven walls, each with a guardian, the [nirux-iv](https://github.com/nirucon/nirux-iv) repository |

Sequels are titled `NIRUX II - SUBTITLE`, `NIRUX III - SUBTITLE` and so
on, and live in their own repositories as NIRUX extras. Each repository
has its own design notes in `docs/`.
