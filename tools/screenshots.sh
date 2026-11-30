#!/bin/sh
# Write the README's screenshots to docs/screenshots (a development tool;
# needs python3 with Pillow). Run from the repository root after
# `cargo build --release`.
set -eu
BIN=${CARGO_TARGET_DIR:-target}/release/nirux-iv
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT
shot() {
    "$BIN" --snap "$2" "$3" "$T/$1.ppm"
    python3 - "$T/$1.ppm" "docs/screenshots/$1.png" <<'PY'
import sys
from PIL import Image
im = Image.open(sys.argv[1]).resize((320, 200), Image.NEAREST).resize((960, 600), Image.NEAREST)
# An exact palette of the colours used (never more than the C64's 16 and
# the theme's 3), so nothing is merged.
cols = [c for _, c in im.getcolors(256)]
pal = Image.new("P", (1, 1))
pal.putpalette([v for c in cols for v in c] + [0] * (768 - 3 * len(cols)))
im.quantize(palette=pal, dither=Image.Dither.NONE).save(sys.argv[2], optimize=True)
PY
}
mkdir -p docs/screenshots
shot title title 200
shot story story2 420
shot briefing brief1 120
shot legend brief1 1100
shot wall1 wall1 900
shot drift wall6 1500
shot glass wall9 1300
shot dark wall15 700
shot bells wall18 1200
shot pipes wall26 1600
shot last-wall wall35 1500
shot breacher boss1 1500
shot sandglass boss2 1500
shot bell-daemon boss3 1500
shot forkbomb boss4 2600
shot static boss5 3000
shot clear clear 200
shot ending ending 760
ls -l docs/screenshots
