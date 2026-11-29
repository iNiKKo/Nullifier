#!/usr/bin/env bash
# nullifier-launch — Linux/macOS launcher. Settings come from launcher/profiles.json
# so Windows and Linux never disagree about what "best settings" means.
#
#   ./launcher/nullifier-launch.sh --detect          show hardware + chosen profile
#   ./launcher/nullifier-launch.sh --list            list profiles
#   ./launcher/nullifier-launch.sh --game DIR        play
#   ./launcher/nullifier-launch.sh --game DIR --warm translate shaders offline
#   ./launcher/nullifier-launch.sh --game DIR --safe play, no send-ahead
#
# Anything you export overrides the profile (VICTORY_*, VKD3D_*).
set -uo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/.." && pwd)"
PROFILES="${VICTORY_PROFILES:-$HERE/profiles.json}"

GAME="${VICTORY_GAME_DIR:-}"
BIN="${VICTORY_BIN:-}"
TITLE_EXE="${VICTORY_TITLE_EXE:-game_scarlett_master.exe}"
FORCE_PROFILE=""
EXTRA_PROFILE=()
MODE="play"
PASSTHRU=()
CONSOLE="${VICTORY_CONSOLE:-}"

# vkd3d-proton builds older than this segfault RADV on the first world mesh
# pipeline (exit 3). Proton Experimental ships 5742+.
MIN_VKD3D=5742

while [ $# -gt 0 ]; do
  case "$1" in
    --detect) MODE="detect"; shift ;;
    --warm) MODE="warm"; shift ;;
    --list) MODE="list"; shift ;;
    --game) GAME="${2:-}"; shift 2 ;;
    --bin) BIN="${2:-}"; shift 2 ;;
    --profile) FORCE_PROFILE="${2:-}"; shift 2 ;;
    --safe) EXTRA_PROFILE+=(safe); shift ;;
    --series-s) echo "warning: Series S renders BLACK on this build (docs/FINDINGS.md 3.14); continuing anyway" >&2; CONSOLE="series-s"; shift ;;
    --diagnostics) EXTRA_PROFILE+=(diagnostics); shift ;;
    --) shift; PASSTHRU=("$@"); break ;;
    -h|--help) sed -n '2,14p' "$0"; exit 0 ;;
    *) echo "unknown argument: $1 (try --help)" >&2; exit 2 ;;
  esac
done

command -v python3 >/dev/null || { echo "python3 is required to read profiles.json" >&2; exit 2; }

say() { printf '%-24s %s\n' "$1" "$2"; }

# ---------------- hardware ----------------
case "$(uname -s)" in
  Linux) OS=linux ;;
  Darwin) OS=macos ;;
  *) OS=unknown ;;
esac

if [ "$OS" = linux ]; then
  line=$(lspci -nn 2>/dev/null | grep -iE 'vga|3d|display' | head -1)
  case "$line" in
    *[Nn][Vv][Ii][Dd][Ii][Aa]*) VENDOR=nvidia ;;
    *[Aa][Mm][Dd]*|*[Aa][Tt][Ii]*) VENDOR=amd ;;
    *[Ii][Nn][Tt][Ee][Ll]*) VENDOR=intel ;;
    *) VENDOR=unknown ;;
  esac
  # Video memory of a card of that vendor, the largest if there are several.
  # The NVIDIA driver has no mem_info_vram_total, so it is asked through
  # nvidia-smi; the first such file belonged to another card (512 MB of an
  # integrated one beside an RTX 5080), and with no such file the answer was
  # 0, so no profile with vram_min_mb matched an NVIDIA card.
  VRAM=0
  if [ "$VENDOR" = nvidia ]; then
    if command -v nvidia-smi >/dev/null 2>&1; then
      for v in $(nvidia-smi --query-gpu=memory.total --format=csv,noheader,nounits 2>/dev/null); do
        case "$v" in ''|*[!0-9]*) continue ;; esac
        if [ "$v" -gt "$VRAM" ]; then VRAM=$v; fi
      done
    fi
  else
    case "$VENDOR" in amd) id=0x1002 ;; intel) id=0x8086 ;; *) id= ;; esac
    for f in /sys/class/drm/card*/device/mem_info_vram_total; do
      [ -r "$f" ] || continue
      if [ -n "$id" ] && [ "$(cat "${f%/*}/vendor" 2>/dev/null)" != "$id" ]; then continue; fi
      v=$(( $(cat "$f") / 1048576 ))
      if [ "$v" -gt "$VRAM" ]; then VRAM=$v; fi
    done
  fi
else
  VENDOR=apple; VRAM=0
fi

# ---------------- profile ----------------
resolve() { # prints KEY=VALUE lines
  python3 - "$PROFILES" "$OS" "$VENDOR" "$VRAM" "$FORCE_PROFILE" "$MODE" "${EXTRA_PROFILE[@]:-}" <<'PY'
import json, sys
path, os_name, vendor, vram, forced, mode, *extras = sys.argv[1:]
data = json.load(open(path))
profiles = data["profiles"]
overrides = {o["name"]: o for o in data.get("overrides", [])}

if mode == "list":
    for p in profiles:
        m = p["match"]
        print(f'{p["name"]:<20} os={m.get("os","*"):<8} vendor={m.get("vendor","*"):<8} '
              f'confidence={p.get("confidence","?"):<12} {p.get("note","")[:70]}')
    sys.exit(0)

def applies(p):
    m = p["match"]
    if m.get("os", "*") not in ("*", os_name): return False
    if m.get("vendor", "*") not in ("*", vendor): return False
    try: v = int(vram)
    except ValueError: v = 0
    if "vram_min_mb" in m and v < m["vram_min_mb"]: return False
    if "vram_max_mb" in m and v > m["vram_max_mb"]: return False
    return True

chosen = None
if forced:
    chosen = next((p for p in profiles if p["name"] == forced), None)
if chosen is None:
    chosen = next((p for p in profiles if applies(p)), None)
if chosen is None:
    print(f'PROFILE_ERROR=no profile applies to os={os_name} vendor={vendor} vram={vram}', file=sys.stderr)
    sys.exit(3)

sets = dict(data.get("defaults", {}))
sets.update(chosen["sets"])
for name in extras:
    if not name: continue
    o = overrides.get(name)
    if o: sets.update(o["sets"])

print(f'PROFILE_NAME={chosen["name"]}')
print(f'PROFILE_NOTE={chosen.get("note","")}')
print(f'PROFILE_CONF={chosen.get("confidence","?")}')
for k, v in sorted(sets.items()):
    print(f"{k}={v}")
PY
}

RESOLVED=$(resolve) || { echo "could not resolve a profile" >&2; exit 3; }

if [ "$MODE" = "list" ]; then echo "$RESOLVED"; exit 0; fi

PROFILE_NAME=$(echo "$RESOLVED" | sed -n 's/^PROFILE_NAME=//p')
PROFILE_NOTE=$(echo "$RESOLVED" | sed -n 's/^PROFILE_NOTE=//p')
PROFILE_CONF=$(echo "$RESOLVED" | sed -n 's/^PROFILE_CONF=//p')

# Profile values do not override what the user already exported.
while IFS='=' read -r k v; do
  case "$k" in PROFILE_*|"") continue ;; esac
  [ -n "${!k:-}" ] || export "$k=$v"
done <<< "$(echo "$RESOLVED" | grep -vE '^PROFILE_')"

# ---------------- which proton, which wineserver ----------------
STEAM_ROOT="${STEAM_ROOT:-$HOME/.local/share/Steam}"
PROTON="${VICTORY_PROTON:-}"
if [ -z "$PROTON" ]; then
  # Proton Experimental's wine first: measured ~25% cheaper per frame than
  # GE-Proton11-10's (1,493/1,441 vs 1,965 ms) on the same build and profile.
  for d in "$STEAM_ROOT/steamapps/common/Proton - Experimental" "$STEAM_ROOT/compatibilitytools.d"/GE-Proton*; do
    [ -x "$d/files/bin/wine" ] && { PROTON="$d"; break; }
  done
fi

# Wine's server walked a list of every view the title has mapped (tens of
# thousands) at each map and unmap, until Wine commit 3217449b1f71 of
# 2026-11-25. tools/build-wineserver.sh builds this Proton's server with that
# commit; on an RTX 5080 the world ran at 3.5 fps with it and 0.6-0.7 without
# (docs/FINDINGS.md 2.5). VICTORY_WINESERVER=0 leaves it unused, and
# VICTORY_WINESERVER=PATH names another server binary to start.
WS_DIR="${VICTORY_WINESERVER_DIR:-$HOME/.local/share/nullifier/wineserver}"
WS=""       # the server to start before wine; empty: wine starts Proton's own
WS_SAYS=""  # one line for --detect and the log
# Whether a wineserver binary has upstream's tree (not "grep -q": with
# pipefail, a match that makes nm die writing counts as a failure).
has_tree() { [ -n "$(nm "$1" 2>/dev/null | grep ' compare_memory_views$')" ]; }
if [ -z "$PROTON" ]; then
  WS_SAYS="no Proton found"
elif [ "${VICTORY_WINESERVER:-}" = 0 ]; then
  WS_SAYS="Proton's own (VICTORY_WINESERVER=0)"
elif [ -n "${VICTORY_WINESERVER:-}" ]; then
  WS="$VICTORY_WINESERVER"; WS_SAYS="$WS (VICTORY_WINESERVER)"
elif has_tree "$PROTON/files/bin/wineserver"; then
  WS_SAYS="Proton's own, which keeps views in a tree"
elif [ ! -x "$WS_DIR/bin/wineserver" ]; then
  WS_SAYS="Proton's own, which searches a list for every view: run tools/build-wineserver.sh"
elif [ "$(sed -n 1p "$WS_DIR/built-for" 2>/dev/null)" != "$(cat "$PROTON/version" 2>/dev/null)" ]; then
  WS_SAYS="Proton's own: the server in $WS_DIR was built for another Proton version, run tools/build-wineserver.sh again"
else
  WS="$WS_DIR/bin/wineserver"; WS_SAYS="$WS (views in a tree)"
fi

if [ "$MODE" = "detect" ]; then
  say "OS" "$OS $(uname -r)"
  say "GPU vendor" "$VENDOR"
  say "VRAM" "$VRAM MB"
  say "profile" "$PROFILE_NAME ($PROFILE_CONF)"
  [ "$OS" = linux ] && say "wineserver" "$WS_SAYS"
  echo
  env | grep -E '^(VICTORY_|VKD3D_)' | sort | sed 's/^/  /'
  echo
  say "why" "$PROFILE_NOTE"
  exit 0
fi

case "$OS" in
  macos) echo "macOS is not supported yet: needs a Metal/D3D12 path (see docs/ROADMAP.md)." >&2; exit 4 ;;
  unknown) echo "unsupported operating system: $(uname -s)" >&2; exit 4 ;;
esac

# ---------------- proton ----------------
[ -n "$PROTON" ] || { echo "no Proton found under $STEAM_ROOT (set VICTORY_PROTON)" >&2; exit 2; }

vkd3d_build() { cat "$1/files/lib/wine/vkd3d-proton/version" 2>/dev/null | grep -oE 'vkd3d-1\.1-[0-9]+' | grep -oE '[0-9]+$' || echo 0; }
newest_proton() {
  local d best="" b=0 n
  for d in "$STEAM_ROOT/compatibilitytools.d"/GE-Proton* "$STEAM_ROOT/steamapps/common/Proton - Experimental"; do
    [ -d "$d" ] || continue
    n=$(vkd3d_build "$d"); [ "$n" -gt "$b" ] && { b=$n; best=$d; }
  done
  echo "$best"
}

export STEAM_COMPAT_CLIENT_INSTALL_PATH="$STEAM_ROOT"
export STEAM_COMPAT_DATA_PATH="${VICTORY_PREFIX:-$HOME/.local/share/nullifier/prefix}"
export WINEPREFIX="$STEAM_COMPAT_DATA_PATH/pfx"
export WINEDEBUG="${WINEDEBUG:--all}"
export WINEDLLOVERRIDES="d3d12=n;d3d12core=n;dxgi=n"
export PROTONFIXES_DISABLE=1

VKFILE="$STEAM_COMPAT_DATA_PATH/.vkd3d-build"
INSTALLED=$(cat "$VKFILE" 2>/dev/null || echo 0)

if [ ! -d "$WINEPREFIX" ]; then
  echo "first run: creating the wine prefix through Proton (a minute or two)" >&2
  "$PROTON/proton" run 'C:\windows\system32\cmd.exe' /c exit >/dev/null 2>&1 || true
fi

if [ "$INSTALLED" -lt "$MIN_VKD3D" ] && [ "$(vkd3d_build "$PROTON")" -lt "$MIN_VKD3D" ]; then
  NEW=$(newest_proton)
  if [ -n "$NEW" ] && [ "$(vkd3d_build "$NEW")" -ge "$MIN_VKD3D" ] && [ -d "$WINEPREFIX/drive_c/windows/system32" ]; then
    echo "installing vkd3d-proton $(vkd3d_build "$NEW") from $(basename "$NEW") (this Proton ships $(vkd3d_build "$PROTON"))" >&2
    SYS32="$WINEPREFIX/drive_c/windows/system32"
    for f in d3d12.dll d3d12core.dll; do
      [ -f "$SYS32/$f.bak" ] || cp -n "$SYS32/$f" "$SYS32/$f.bak" 2>/dev/null
      cp "$NEW/files/lib/wine/vkd3d-proton/x86_64-windows/$f" "$SYS32/$f"
    done
    vkd3d_build "$NEW" > "$VKFILE"
  else
    echo "warning: no installed Proton has vkd3d-proton >= $MIN_VKD3D; AMD cards may segfault on world pipelines" >&2
  fi
fi

# ---------------- vram hogs ----------------
if command -v systemctl >/dev/null && systemctl --user is-active --quiet assistant-brain.service 2>/dev/null; then
  echo "warning: assistant-brain.service holds ~11 GB VRAM" >&2
  echo "         systemctl --user stop assistant-watchdog.service assistant-brain.service" >&2
fi
pgrep -x ollama >/dev/null 2>&1 && echo "warning: ollama is running and will share VRAM" >&2
pgrep -x llama-server >/dev/null 2>&1 && echo "warning: llama-server is running and will share VRAM" >&2

# ---------------- overlay ----------------
if [ "${MANGOHUD:-0}" = 1 ]; then
  if [ -d "$HOME/.local/lib/mangohud" ]; then
    export VK_LAYER_PATH="$HOME/.local/share/vulkan/implicit_layer.d${VK_LAYER_PATH:+:$VK_LAYER_PATH}"
    export LD_LIBRARY_PATH="$HOME/.local/lib/mangohud${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
    export MANGOHUD_CONFIGFILE="${MANGOHUD_CONFIGFILE:-$HOME/.config/MangoHud/MangoHud.conf}"
    say "overlay" "MangoHud on (Shift+F12 hides/shows)"
  else
    echo "warning: MangoHud is not installed under ~/.local; run tools/profile.sh --install" >&2
    unset MANGOHUD
  fi
fi

# ---------------- go ----------------
[ -n "$GAME" ] || { echo "need --game DIR (or VICTORY_GAME_DIR)" >&2; exit 2; }
[ -d "$GAME" ] || { echo "not a directory: $GAME" >&2; exit 2; }
[ -n "$BIN" ] || BIN="$ROOT/target/x86_64-pc-windows-msvc/diag/victory.exe"
[ -f "$BIN" ] || { echo "no nullifier.exe at $BIN; build it first (see AGENTS.md)" >&2; exit 2; }

# ---------------- wineserver ----------------
# wine only ever starts the server that lies beside it, so another one is
# started here first: wine then finds the prefix served. A server stays for
# 3 s after its last program: one left by the run before is waited for, so
# that this run is served by the server it names.
ours() { # whether a running wineserver is the binary $1
  local p want; want=$(readlink -f "$1")
  for p in $(pgrep -x wineserver); do
    [ "$(readlink -f "/proc/$p/exe" 2>/dev/null)" = "$want" ] && return 0
  done
  return 1
}
timeout 10 "$PROTON/files/bin/wineserver" -w 2>/dev/null
if [ -n "$WS" ]; then
  if [ ! -x "$WS" ]; then
    echo "warning: no wineserver at $WS; Proton's own will serve" >&2
  else
    "$WS"; code=$?
    # 2: a server holds the prefix already.
    if [ "$code" != 0 ] && ! ours "$WS"; then
      echo "warning: $WS did not start (exit $code): the prefix is served by another wineserver" >&2
    fi
  fi
fi
echo "wineserver: $WS_SAYS" >&2

WIN_GAME="Z:${GAME//\//\\}"
WIN_BIN="Z:${BIN//\//\\}"

# This branch runs the VIctory-NVIDIA engine (`victory play`). The profile's
# values go in as --set (its own play settings are applied first, so these
# win); DLSS and frame generation are off unless the profile asks, because
# frame-generation readiness costs frame rate and DLSS needs NVIDIA's files.
SET_ARGS=()
while IFS='=' read -r k v; do
  case "$k" in VICTORY_*) SET_ARGS+=(--set "$k=$v") ;; esac
done <<< "$(echo "$RESOLVED" | grep -vE '^PROFILE_')"

DLSS_ARGS=(--dlss off)
case "${VICTORY_DLSS:-0}" in
  1|on|true) DLSS_ARGS=(--dlss "${VICTORY_DLSS_MODE:-quality}") ;;
  dlaa|quality|balanced|performance|ultraperformance) DLSS_ARGS=(--dlss "$VICTORY_DLSS") ;;
esac

FG_ARGS=(--no-framegen-ready)
if [ -n "${VICTORY_FRAMEGEN_X:-}" ]; then
  case "$VICTORY_FRAMEGEN_X" in ''|0) ;; *) FG_ARGS=(--framegen "$VICTORY_FRAMEGEN_X") ;; esac
fi

FPS_ARGS=(--fps 1000)
[ -n "${VICTORY_FPS_CAP:-}" ] && [ "$VICTORY_FPS_CAP" -gt 0 ] 2>/dev/null && FPS_ARGS=(--fps "$VICTORY_FPS_CAP")

CONSOLE_ARGS=()
[ "$CONSOLE" = series-s ] && CONSOLE_ARGS=(--series_s)

if [ "$MODE" = warm ]; then
  exec "$PROTON/files/bin/wine" "$WIN_BIN" play "$WIN_GAME\\$TITLE_EXE" --preload "${DLSS_ARGS[@]}" "${FG_ARGS[@]}" "${FPS_ARGS[@]}" "${CONSOLE_ARGS[@]}" "${SET_ARGS[@]}" "${PASSTHRU[@]}"
fi
exec "$PROTON/files/bin/wine" "$WIN_BIN" play "$WIN_GAME\\$TITLE_EXE" "${DLSS_ARGS[@]}" "${FG_ARGS[@]}" "${FPS_ARGS[@]}" "${CONSOLE_ARGS[@]}" "${SET_ARGS[@]}" "${PASSTHRU[@]}"
