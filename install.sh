#!/usr/bin/env bash
# Nullifier, one command:
#   curl -fsSL https://raw.githubusercontent.com/iNiKKo/Nullifier/main/install.sh | bash
#
# Clones into ~/Nullifier (override with NULLIFIER_DIR), builds the engine,
# builds the fast graphics server (optional), builds the launcher and opens it.
# NULLIFIER_NO_LAUNCH=1 stops before opening the window.
set -euo pipefail

REPO="${NULLIFIER_REPO:-https://github.com/iNiKKo/victory-universal.git}"
DIR="${NULLIFIER_DIR:-$HOME/Nullifier}"

command -v git >/dev/null || { echo "git is required"; exit 1; }

if [ ! -d "$DIR/.git" ]; then
  echo "== cloning into $DIR"
  git clone --depth 1 "$REPO" "$DIR"
fi
cd "$DIR"

echo "== building the engine (about ten minutes the first time)"
./tools/setup.sh

echo "== building the fast graphics server (optional, several times faster)"
./tools/build-wineserver.sh || echo "   skipped; the launcher can build it later"

echo "== building the launcher"
# setup.sh installs Rust with --no-modify-path, so it is not on PATH here:
# use it directly instead of `Nullifier.sh`, which builds and then *starts*
# the window (it opened once during the build and once at the end, and
# NULLIFIER_NO_LAUNCH did not stop the first one; issue #102).
CARGO="${CARGO:-}"
if [ -z "$CARGO" ] && command -v cargo >/dev/null 2>&1; then
  CARGO="$(command -v cargo)"
elif [ -z "$CARGO" ] && [ -x "$HOME/.local/nullifier-toolchain/cargo/bin/cargo" ]; then
  export RUSTUP_HOME="$HOME/.local/nullifier-toolchain/rustup"
  export CARGO_HOME="$HOME/.local/nullifier-toolchain/cargo"
  CARGO="$CARGO_HOME/bin/cargo"
fi
if [ -n "$CARGO" ]; then
  "$CARGO" build --release --manifest-path tools/launcher/Cargo.toml
else
  echo "Rust was not found: run ./tools/setup.sh once, then ./Nullifier.sh" >&2
  exit 1
fi

echo
echo "Done. In the window: drop your game folder on the page and press Play."
[ "${NULLIFIER_NO_LAUNCH:-0}" = 1 ] || exec ./Nullifier.sh
