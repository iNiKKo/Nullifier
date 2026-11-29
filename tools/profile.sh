#!/usr/bin/env bash
# Profiling helpers around the launcher: the MangoHud overlay, RenderDoc and
# perf. Usage:
#   tools/profile.sh --overlay  [launcher args...]
#   tools/profile.sh --renderdoc [launcher args...]
#   tools/profile.sh --perf [seconds]
#   tools/profile.sh --install
set -euo pipefail
ROOT="$(cd "$(dirname "$(readlink -f "$0")")/.." && pwd)"
MANGO_LIB="$HOME/.local/lib/mangohud"
MANGO_LAYERS="$HOME/.local/share/vulkan/implicit_layer.d"
RENDERDOC="$HOME/.local/renderdoc"
PERF_OUT="${PERF_OUT:-/tmp/opencode/nullifier.perf}"

case "${1:-}" in
  --overlay)
    shift
    export MANGOHUD=1
    export VK_LAYER_PATH="$MANGO_LAYERS${VK_LAYER_PATH:+:$VK_LAYER_PATH}"
    export LD_LIBRARY_PATH="$MANGO_LIB${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
    export MANGOHUD_CONFIGFILE="${MANGOHUD_CONFIGFILE:-$ROOT/tools/mangohud/MangoHud.conf}"
    [ -f "$MANGOHUD_CONFIGFILE" ] || export MANGOHUD_CONFIGFILE="$HOME/.config/MangoHud/MangoHud.conf"
    echo "MangoHud overlay on; Shift+F12 hides/shows it." >&2
    exec "$ROOT/launcher/nullifier-launch.sh" "$@"
    ;;
  --renderdoc)
    shift
    if [ ! -d "$RENDERDOC" ]; then
      echo "RenderDoc is not installed; run tools/profile.sh --install" >&2
      exit 2
    fi
    export ENABLE_VULKAN_RENDERDOC_CAPTURE=1
    export VK_INSTANCE_LAYERS="VK_LAYER_RENDERDOC_Capture${VK_INSTANCE_LAYERS:+:$VK_INSTANCE_LAYERS}"
    export VK_LAYER_PATH="$RENDERDOC/etc/vulkan/implicit_layer.d${VK_LAYER_PATH:+:$VK_LAYER_PATH}"
    export LD_LIBRARY_PATH="$RENDERDOC/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
    export RENDERDOC_CAPTUREOPTS="--capture-file /tmp/opencode/nullifier-capture"
    echo "RenderDoc is armed: press F12 in the game to capture a frame." >&2
    exec "$ROOT/launcher/nullifier-launch.sh" "$@"
    ;;
  --perf)
    seconds="${2:-60}"
    mkdir -p "$(dirname "$PERF_OUT")"
    echo "perf record for ${seconds}s; reproduce the slow spot now." >&2
    perf record -F 499 -g --call-graph dwarf -o "$PERF_OUT" -- \
      timeout "$seconds" "$ROOT/launcher/nullifier-launch.sh" --game "${VICTORY_GAME_DIR:?set VICTORY_GAME_DIR}" || true
    echo "report:" >&2
    perf report -i "$PERF_OUT" --stdio 2>/dev/null | head -60
    echo "full report: perf report -i $PERF_OUT" >&2
    ;;
  --install)
    # RenderDoc's official Linux tarball ships a layer manifest whose
    # library_path is the build path /io/dist/lib/librenderdoc.so; the
    # Vulkan loader then says "Requested layer ... failed to load". Point it
    # at the extracted library and make it visible to the loader.
    manifest="$RENDERDOC/etc/vulkan/implicit_layer.d/renderdoc_capture.json"
    if [ -f "$manifest" ] && grep -q '/io/dist/lib/librenderdoc.so' "$manifest"; then
      python3 - "$manifest" "$RENDERDOC/lib/librenderdoc.so" <<'PY2'
import json, sys, pathlib
p = pathlib.Path(sys.argv[1])
d = json.loads(p.read_text())
d["layer"]["library_path"] = sys.argv[2]
p.write_text(json.dumps(d, indent=2) + "\n")
print("patched", p, "->", sys.argv[2])
PY2
    fi
    mkdir -p "$HOME/.local/share/vulkan/implicit_layer.d"
    [ -f "$manifest" ] && ln -sf "$manifest" "$HOME/.local/share/vulkan/implicit_layer.d/renderdoc_capture.json"
    echo "MangoHud: ${MANGO_LIB:-missing}"
    echo "RenderDoc: ${RENDERDOC:-missing} ($RENDERDOC/bin/renderdoccmd)"
    echo "perf: $(command -v perf || echo missing)"
    echo "nvtop: $(command -v nvtop || echo missing)"
    ;;
  -h|--help|"")
    sed -n '2,9p' "$0"
    ;;
  *)
    echo "unknown mode: $1" >&2
    sed -n '2,9p' "$0" >&2
    exit 2
    ;;
esac
