#!/usr/bin/env bash
# nullifier-nvidia — run the VIctory-NVIDIA engine (this branch) under Wine.
#
# This branch is the NVIDIA fork's engine as it is: it has the descriptor
# sync, submission line, F1 menu, DLSS and frame generation that our AMD
# branch cannot express. It is kept separate because merging it into the AMD
# engine conflicts in 528 places.
#
# The launch here is the safe one for a card without DLSS: DLSS and frame
# generation off, the AMD profile's switches passed as --set. On Linux/Wine
# use it to compare this engine against ours on the same scene.
#
#   VICTORY_GAME_DIR=/path/to/dump ./Nullifier-NVIDIA.sh
#
# NVIDIA's and AMD's DLLs are not in the repository; DLSS stays off without
# them.
set -uo pipefail

HERE="$(cd "$(dirname "$(readlink -f "$0")")" && pwd)"
GAME="${VICTORY_GAME_DIR:-}"
TITLE_EXE="${VICTORY_TITLE_EXE:-game_scarlett_master.exe}"
BIN="${VICTORY_BIN:-$HERE/target/x86_64-pc-windows-msvc/diag/victory.exe}"

[ -n "$GAME" ] || { echo "need VICTORY_GAME_DIR=/path/to/dump" >&2; exit 2; }
[ -d "$GAME" ] || { echo "not a directory: $GAME" >&2; exit 2; }
[ -f "$BIN" ] || {
  echo "no victory.exe at $BIN; build it first:" >&2
  echo "  cargo xwin build --profile diag -p victory --target x86_64-pc-windows-msvc" >&2
  exit 2
}

STEAM_ROOT="${STEAM_ROOT:-$HOME/.local/share/Steam}"
PROTON="${VICTORY_PROTON:-}"
if [ -z "$PROTON" ]; then
  for d in "$STEAM_ROOT/steamapps/common/Proton - Experimental" "$STEAM_ROOT/compatibilitytools.d"/GE-Proton*; do
    [ -x "$d/files/bin/wine" ] && { PROTON="$d"; break; }
  done
fi
[ -n "$PROTON" ] || { echo "no Proton wine found; set VICTORY_PROTON" >&2; exit 2; }

WIN_GAME="Z:${GAME//\//\\}"
WIN_BIN="Z:${BIN//\//\\}"

# The same prefix and DLL overrides as our launcher: it is where the
# vkd3d-proton d3d12.dll is installed.
export STEAM_COMPAT_CLIENT_INSTALL_PATH="$STEAM_ROOT"
export STEAM_COMPAT_DATA_PATH="${VICTORY_PREFIX:-$HOME/.local/share/nullifier/prefix}"
export WINEPREFIX="$STEAM_COMPAT_DATA_PATH/pfx"
export WINEDEBUG="${WINEDEBUG:--all}"
export WINEDLLOVERRIDES="d3d12=n;d3d12core=n;dxgi=n"
export PROTONFIXES_DISABLE=1

# The AMD profile's measured values (launcher/profiles.json, linux-amd-16gb).
SETS=(
  VICTORY_TEXTURE_NO_WAIT=0
  VICTORY_LATE_WAIT=1
  VICTORY_WIDE_BACK=1
  VICTORY_CARD_BUFFERS_MIN_MB=1
  VICTORY_CARD_BUFFERS_MB=1024
  VICTORY_TEXTURE_BUDGET_MB=10240
  VICTORY_TEXTURE_QUEUE_MB=1024
  VICTORY_TEXTURE_QUEUE_MS=1000
  VICTORY_HEAP_RECHECK_EVERY=8
  VICTORY_INDIRECT_WINDOW=1
  VICTORY_INDIRECT_RUNS=1
  VICTORY_CARD_HASH_LANES=1
  VICTORY_HEAP_RECHECK_LOOKS=2048
  VICTORY_CARD_AWAKE=1
)

ARGS=(play "$WIN_GAME\\$TITLE_EXE" --dlss off --fps 1000)
for set in "${SETS[@]}"; do
  ARGS+=(--set "$set")
done

# Their F1 menu is the settings surface; the switches above are the start.
exec "$PROTON/files/bin/wine" "$WIN_BIN" "${ARGS[@]}" "$@"
