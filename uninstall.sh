#!/usr/bin/env bash
# Remove NIRUX IV: the program, its desktop entry and icon.
#
#   ./uninstall.sh           keep settings, progress and high scores
#   ./uninstall.sh --purge   also remove ~/.config/nirux-iv and the
#                            saved progress and high scores
set -euo pipefail
DATA="${XDG_DATA_HOME:-$HOME/.local/share}"
CONFIG="${XDG_CONFIG_HOME:-$HOME/.config}"
APPS="$DATA/applications"

rm -f "$HOME/.local/bin/nirux-iv" "$APPS/nirux-iv.desktop" "$DATA/icons/hicolor/scalable/apps/nirux-iv.svg"
command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$APPS" >/dev/null 2>&1 || true

if [[ ${1:-} == --purge ]]; then
  rm -rf "$CONFIG/nirux-iv" "$DATA/nirux-iv"
  printf "Removed NIRUX IV, its settings, progress and high scores.\n"
else
  printf "Removed NIRUX IV. Settings, progress and high scores were kept (--purge removes them).\n"
fi
