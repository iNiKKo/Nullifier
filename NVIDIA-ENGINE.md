# nvidia-engine: the NVIDIA fork's engine, kept separate

This branch is **`trustno1-coder/VIctory-NVIDIA`'s engine as it is** (commit
`829188e9`, 2026-11-29), not our AMD engine. It is here because the two
cannot be merged: a merge conflicts in **68 files and 528 hunks** (`host.rs`
alone 87), with 254k lines of divergence. Porting its switches one by one into
our engine is not possible either: the descriptor-heap sync, the submission
line, `THIN`, `UPLOAD_AHEAD`, `SOFT_VIEWS`, `TEXTURE_POOL`, `CARD_STEPS` and
the frame-generation path live in code this fork does not have.

What this branch gives you today:

- The full switch set from the Fingy build's `Play-VIctory.cmd`, including the
  F1 settings menu, the F3 panel and preloading.
- DLSS Super Resolution, DLSS Frame Generation and AMD FSR 3 frame generation
  (users supply NVIDIA's or AMD's signed DLLs; nothing is in the tree).
- A Linux launcher for Wine: `Nullifier-NVIDIA.sh`, DLSS and frame generation
  off, our AMD profile's measured switches passed as `--set`.

Build (Linux, cross-compiling):

```bash
cargo xwin build --profile diag -p victory --target x86_64-pc-windows-msvc
VICTORY_GAME_DIR=/path/to/dump ./Nullifier-NVIDIA.sh
```

It builds on this machine (diag, 25 s with the dependency cache warm). It
keeps its own cache: `%LOCALAPPDATA%\victory\cache` under the Wine prefix,
separate from our engine's `nullifier\cache`, so its first start translates
the shaders again (about 10 minutes) before a frame rate can be compared.

What does *not* transfer to the AMD branch, and why:

| Feature | Runs on RX 9070 XT? | Why |
|---|---|---|
| DLSS Super Resolution | no | NVIDIA RTX only (NGX) |
| DLSS Frame Generation | no | RTX 40/50 only, needs HAGS |
| AMD FSR 3 frame generation | maybe | 2× at most, Series S only, needs `THIN`; FidelityFX's DX12 interpolation swap chain under vkd3d is untested |
| The switch set's CPU/memory work | yes, but | it is this branch's code; our engine lacks the structures |

Nothing here is pushed: it is a local branch until the engine is measured on
this machine against ours.
