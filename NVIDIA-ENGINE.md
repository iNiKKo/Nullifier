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

## For an NVIDIA tester (Windows)

This branch is the branch to hand to someone with an RTX card. Windows is
their engine's home platform; nothing here is NVIDIA-proprietary except the
DLLs the tester downloads themselves.

1. Clone this repository and check out the branch:

   ```powershell
   git clone https://github.com/iNiKKo/victory-universal
   cd victory-universal
   git checkout nvidia-engine
   ```

2. Install the pinned Rust toolchain (`rust-toolchain.toml`) and the Visual
   Studio Build Tools with "Desktop development with C++".
3. Fetch NVIDIA's Streamline files once (about 70 MB, from NVIDIA's GitHub,
   checks their signature; DLSS and frame generation do nothing without
   them):

   ```powershell
   .\Get-NVIDIA-DLSS.cmd
   ```

4. Build the runner:

   ```powershell
   cargo build --release -p victory
   ```

5. Play, with their measured Series X launcher:

   ```powershell
   scripts\play-nvidia.ps1 -Exe 'D:\Games\MyDump\game_scarlett_master.exe' -FrameGen
   ```

   or straight from the runner:

   ```powershell
   .\target\release\victory.exe play 'D:\Games\MyDump\game_scarlett_master.exe' --dlss quality --framegen 2
   ```

   `--framegen 2..6` needs an RTX 40 (2x) or RTX 50 (2x-6x) and hardware-
   accelerated GPU scheduling on. RTX 20/30 fall back to AMD FSR 3 (2x) or
   the third-party MFG Unlocker; `--fg-type auto` chooses.
6. In the game, **F1** is their settings menu and **F3** the stats panel.
   Settings, caches and logs go to `%LOCALAPPDATA%\victory`.

What the tester should report: GPU and driver, the scene, rendered fps, shown
fps with frame generation, and whether it ran past the first boat ride. Those
numbers are the reason this branch exists; our AMD engine cannot run DLSS or
DLSS-G at all.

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
