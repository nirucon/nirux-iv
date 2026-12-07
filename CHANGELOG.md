# Changelog

# NIRUX IV 0.1.2

- Releases also publish the program, its desktop entry and icon as separate assets
  with `SHA256SUMS` over every asset and a `nirux-app` descriptor, so
  NIRUX can stage the app into a program generation and update it with
  zstd deltas. The prebuilt bundle and its `.sha256` are still published
  for older NIRUX installers; `tools/bundle.sh` builds and checks both and
  packs the bundle with normalised file modes.

# NIRUX IV 0.1.1

Prebuilt.

- Every release now carries a prebuilt x86_64 Linux bundle,
  `nirux-iv-VERSION-x86_64-linux.tar.gz` with its `.sha256`. It is built on
  Debian 12 and needs glibc 2.36 or newer (Debian 12 and 13, Arch, Void
  glibc). NIRUX installs it in seconds instead of building with cargo.
- `./install.sh --prebuilt DIR` installs an unpacked bundle after checking
  every file against its MANIFEST, with the same files and steps as before.
  Plain `./install.sh` still builds from source.
- `tools/bundle.sh` makes the bundle; the release workflow runs it for
  every tag.

# NIRUX IV 0.1.0

The first release of NIRUX IV - THE FIREWALL, the whole game.

- An original C64 style paddle and ball game: the Static builds walls of
  noise at the edge of the world and lays siege to the Firewall. ECHO is
  the signal, NIRUX holds the shield, and every signal lost burns a piece
  of the scarf.
- Five zones of seven walls, each with a guardian: the Outer Rim, the
  Glass Dunes, the Undercroft, Deep Storage and the Edge, each with its
  own colours, background and song. Every wall brings something: noise
  and hardened noise, firewall stones, static seeds that regrow noise,
  forks, explosive packets, mirrors, deflectors, bit bricks, locks for
  the weapons, portals, cron bells that quicken or slow the signal or
  shift the rows, glass, lamps; wind, darkness with the visor's light, drifting
  rows and walls that sink.
- Five guardians fought with the signal: the Breacher, the Sandglass, the
  Bell Daemon, the Forkbomb and the Static itself, each with a weak point,
  phases and things to dodge.
- Nine power-ups, four daemons and four weapons as diamond icons (the
  Core's mark), with their timers and the weapon's meter in the panel:
  fork, echo hold, wide shield, slow clock, pierce, heavy signal, magnet,
  shield floor and scarf; shrink, reverse, fast signal and fog; the visor
  beam, the charged pulse, homing bits and the Reaper's scythe.
- A signal waiting on the shield rolls along it as the shield moves, with
  a dotted line showing where it will go: that is how it is aimed, at
  the start of a life and with Echo hold.
- The mouse is the way to play: the pointer is held while a wall is
  played and only its motion counts (XInput2 raw motion, or a warped
  pointer), with a sensitivity setting. The keyboard (with acceleration)
  and gamepads (with the analog stick) work too.
- A deterministic simulation at 60 steps a second, apart from the
  drawing: the signal moves in sub-steps of at most a pixel and never
  passes through a brick; the shield's angle comes from where the signal
  lands, never flatter than the least angle; an anti-stall nudges, then
  steers, a signal that breaks nothing.
- Easy, Normal and Hard, zone select, a continue from the start of the
  zone, combos, scores and high scores, the attract mode (the autoplay
  playing), the prologue, zone and guardian briefings with a legend of
  the power-ups, and the ending with credits. A welcome back for those
  who beat an earlier NIRUX game.
- Twelve new songs on the SID-style synthesiser, with the hero's call in
  the title, in "The Call" when the Static falls and in the ending, and a
  sound for every event.
- The autoplay clears all 35 walls and 5 guardians on every difficulty in
  the self test and in `cargo test`. More tests cover the rules one by
  one, the walls' reach, a picture of every screen, the songs and sounds;
  an Xvfb test plays a wall with the mouse, the keyboard, pause and quit.
- The engine comes from NIRUX III: CPU scaling into MIT-SHM at any screen
  size (RENDER scaling stays opt-in), fullscreen or windowed, `--snap`
  pictures without a window, and `--version` for the installer.
- The canon gains NIRUX IV: the Firewall and the Edge, ECHO as NIRUX's
  partner, the shield bearer pose (`Tiny::Hold`) and what comes after.
