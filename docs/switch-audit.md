# Switch audit: the Fingy build against this fork

The `Christmas.zip` package in `~/Downloads` holds **Fingy.exe** (a .NET
launcher) and **`victory-gta6.exe`**, a build of the same project family as
this fork (its strings name `crates\victory-gpu\src\host\two_queues.rs`). It
is not a separate engine, and its launch file `Play-VIctory.cmd` carries **69
`VICTORY_*` switches**: Series S, 2560x1440 with DLSS Quality, frame
generation 5x, no frame cap.

Its frame generation is NVIDIA Streamline (DLSS-G) plus, in the newer public
fork, AMD FSR 3. The source of that work is public: **`trustno1-coder/VIctory-NVIDIA`**
(GPL-3.0, same licence as this repository), and a clone already exists at
`~/victory/VIctory-NVIDIA`. Lines below marked *source: fork* are readable
there. Nine switches exist only in the Fingy build (its own branch), so those
are *description only*.

## Counts

| | |
|---|---|
| Switches in the launch file | 69 |
| This fork reads the same name | 14 |
| Missing | 55 |
| …of which DLSS / frame generation / F1 menu | 11 |
| …of which only in the Fingy build (not in the public fork) | 9 |
| …of which generic performance, memory or picture | 35 |

The values are tuned for a **Series S profile on an RTX card under Windows**.
Copying them wholesale onto an AMD card under Wine is not safe: `HOST_WAVE=32`,
`TEXTURE_NO_WAIT=1`, `RELAY=2` and the DLSS switches are explicitly the wrong
side of measured vendor differences here.

## The 14 names this fork already reads

`✓` marks what `launcher/profiles.json` (`linux-amd-16gb`) already sets.

| Switch | Their value | Ours | What it does |
|---|---|---|---|
| `VICTORY_RELAY` | `2` | not set (NVIDIA profiles: 2) | Sends submissions without waiting for each; stage 2 also relays reads. Our notes say it has crashed AMD drivers. |
| `VICTORY_JOIN_COPIES` | `1` | not set | Joins a title copy that continues the previous one into one step. |
| `VICTORY_WIDE_BACK` | `1` | `1` ✓ | Snapshots and compares of shader-written ranges run on several threads. |
| `VICTORY_INDIRECT_WINDOW` | `1` | `1` ✓ | Clamps indirect argument buffers a window at a time. |
| `VICTORY_CARD_REHASH_RUNS` | `1` | not set | Re-hashes pieces after upload in runs that touch, not one at a time. |
| `VICTORY_CARD_BUFFERS_MIN_KB` | `64` | not set (NVIDIA: 64) | Compare buffers on the card from this size up. |
| `VICTORY_TEXTURE_NO_WAIT` | `1` | `0` ✓ | Show textures before title memory holds still. **AMD profiles wait on purpose.** |
| `VICTORY_HOST_WAVE` | `32` | engine default (64) | Host shader wave width. **32 is NVIDIA; AMD stays at 64.** |
| `VICTORY_AMBIENT` | `0.8` | not set (off) | Stand-in for the indirect light rays would bring; unset means the title's own output. |
| `VICTORY_AMBIENT_AIR` | `1.5` | not set | Fog/air scatter cap, as a multiple of the light around (unset: the title's). |
| `VICTORY_FRAME_INTERVAL_MS` | `0` | not set | Our frame clock's interval; 0 removes our wait. |
| `VICTORY_TITLE_FPS` | `59` | not set | Rate the title is told; 59 instead of its "unlimited" (which halved a scale). |
| `VICTORY_WINDOW_KB` | `1024` | not set | Grid for memory windows with a length (default 4 MiB). |
| `VICTORY_WINDOW_TAILS` | `1` | not set | Start an un-sized window at the ask, not the 4 MiB line below. |

## Missing: submission and CPU work

| Switch | Their value | What it does | Effort |
|---|---|---|---|
| `VICTORY_THIN` | `1` | The second, lighter recording of title lists (also the precondition for frame generation). | **L** |
| `VICTORY_JOIN_PARTS` | `8` | Prepares consecutive parts of submissions — and lists — as one batch on the line's thread. | M |
| `VICTORY_RELAY_COPY` | `1` | The relay's fetches go over the card's copy queue, not the queue that waits. | S |
| `VICTORY_CARD_STEPS` | `2` | Steps that read in-flight title writes run on the card, stage 2. | M |
| `VICTORY_CARD_AWAKE` | `1` | Keeps the card's clocks up between submissions. | **ported** (v0.021) |
| `VICTORY_INDIRECT_BATCH` | `2` | Batches indirect executions of one record; 2 lets a dispatch continue the batch. | S |
| `VICTORY_MAP_THREADS` | `1` | Maps a group of title pages with several threads (`victory-hle`). | S |
| `VICTORY_SYNC_IN_PLACE` | `1` | Reads changed descriptor-heap records where they are and compares as it reads. | S |
| `VICTORY_SPANS_QUICK` | `1` | A slot write with no placed view leaves the spans alone. | S |
| `VICTORY_SYNC_FINE` | `1` | Splits heap-sync work into finer jobs per thread. | S |
| `VICTORY_HEAP_SYNC_FIRST` | `1` | Begins the heap-record round as soon as the submission lock is held. | S |
| `VICTORY_HEAP_SYNC_AT_SUBMIT` | `1` | Heap records are asked for at the title's submit. | S |
| `VICTORY_PREP_PIPELINE` | `1` | Pipeline preparation ahead of the draw that needs it. | **L** (Fingy only) |
| `VICTORY_PREP_HELPERS` | `1` | Two helper threads take copy steps off the submitting thread. | **L** (Fingy only) |
| `VICTORY_SEND_THREAD` | `1` | One thread sends to the card queue in order so preparation never waits. | **L** (Fingy only) |
| `VICTORY_MAX_STEP_MS` | `100` | Longest game step 100 ms instead of 66.7, so the clock keeps up with sound below 15 fps. | S (Fingy only) |

## Missing: textures and memory

| Switch | Their value | What it does | Effort |
|---|---|---|---|
| `VICTORY_TEXTURE_POOL` | `1` | Textures and their staging buffers cut from blocks made once. | M |
| `VICTORY_RIPE_BLOCKS` | `0` | How many pool blocks are made ahead (0: none). | S (with the pool) |
| `VICTORY_SOFT_VIEWS` | `copies` | Views stay in the books alone until the CPU touches them. | M |
| `VICTORY_UPLOAD_AHEAD` | `1` | Texture uploads run on the background copy queue. | M |
| `VICTORY_SHOW_AFTER` | `1` | A slot shows a new texture only once its upload finished. | S |
| `VICTORY_SHOW_NEW_LATER` | `1` | Shows a texture made while older submissions run only after they finish. | S |
| `VICTORY_TEXTURE_CATCHUP` | `0` | The texture pass's catch-up by count (0: plain budget). | S |
| `VICTORY_TEXTURE_STAGE_MS` | `16` | Milliseconds a frame's texture-pass runs take together (their default 250). | S |
| `VICTORY_TEXTURE_HOT_START` | `1` | No whole-texture hash for a texture's first 64 frames. | M (Fingy only) |
| `VICTORY_TEXTURE_HASH_EVERY` | `256` | Re-hash every 256th frame instead of every 8th. | S (Fingy only) |
| `VICTORY_WC_NO_BACK` | `1` | Shader writes into big write-combined copies stay on the card. Measured −5 ms. | **ported** (v0.024) |
| `VICTORY_WC_NO_BACK_MIN_KB` | `1024` | Smallest copy that gets that treatment. | **ported** (v0.024) |
| `VICTORY_QUEUE_HOST_TEXTURES` | `0` | Host-written textures are not queued for the texture pass. | S |
| `VICTORY_TABLED_REREAD` | `1` | A slot read through a table is left out of the queue for the rest of the frame. | S |
| `VICTORY_PRELUDE_UPLOADS` | `1` | Uploads sampled textures in a list's prelude at submission. | M |
| `VICTORY_POOL_SMALL` | `0` | 4 KiB-multiple textures share blocks with 64 KiB ones. | S |
| `VICTORY_POOL_GIVE_UP` | `1` | Pages no view shows that archives can rebuild are given back to Windows. | M (Fingy only) |
| `VICTORY_SHARED_TRIM` | `1` | Idle CPU sides of card copies released after 10 s (0.2–0.4 GB). | S (Fingy only) |
| `VICTORY_RESIDENT_FENCE` | `0` | Texture residency behind a fence waited on by queues. Their notes: 16–19 fps with it, 25–28 without. | S (Fingy only) |
| `VICTORY_LEVELS_ON_DEMAND` | `0` | Tiled levels-on-demand textures (auto below 8 GiB). | S |
| `VICTORY_TEXTURE_ROOM_PERCENT` | `85` | Share of the card budget textures may fill. | S |
| `VICTORY_CARD_ROOM_FOR_TARGETS_MB` | `1536` | Card memory kept free for render targets. | S |

## Missing: pipelines and shaders

| Switch | Their value | What it does | Effort |
|---|---|---|---|
| `VICTORY_PIPELINE_BOOK` | `1` | Keeps every pipeline the title ever made on disk, to pre-make next run. | M |
| `VICTORY_PIPELINE_SLOW` | `0` | No limit on workers making known-slow pipelines (0: title order). | S |
| `VICTORY_PIPELINE_WORKERS` | `12` | Number of pipeline workers. | S |
| `VICTORY_LEAVE_OUT` | `02384a60fda6f2d0,731a39171b568298` | Skips two shaders (face relocation, heat haze) for speed and less smear. | S |
| `VICTORY_EARLY_DEPTH` | `1` | Emulates the console's early depth test. | M |

## Missing: light

| Switch | Their value | What it does | Effort |
|---|---|---|---|
| `VICTORY_AMBIENT_SPECULAR` | `1` | Stand-in reflections where traced rays find nothing (share or `share,sky`). | M |

## Missing: frame generation and the F1 menu (NVIDIA or FSR 3)

| Switch | Their value | What it does | Effort |
|---|---|---|---|
| `VICTORY_DLSS` | `1` | DLSS Super Resolution in place of the title's FidelityFX upscaling. | **L** |
| `VICTORY_DLSS_MODE` | `quality` | Render scale for the upscaler (dlaa … ultraperformance). | **L** |
| `VICTORY_DLSS_PRESET` | `k` | DLSS model preset. | **L** |
| `VICTORY_STREAMLINE_DIR` | `nvidia-sdk\...` | Where NVIDIA's Streamline DLLs are loaded from. | **L** |
| `VICTORY_FRAMEGEN` | `1` | DLSS Frame Generation (or AMD FSR 3) on the present. Needs `THIN`/async submit. | **L** |
| `VICTORY_FRAMEGEN_X` | `5` | Shown frames per rendered one, 2–6 (DLSS-G; FSR 3 is 2x). | **L** |
| `VICTORY_MENU_CONSOLE` | `series-s` | F1 menu: Series X or Series S profile. | M (needs the menu) |
| `VICTORY_MENU_RES` | `1440` | F1 menu: Series X picture size. | M |
| `VICTORY_MENU_FPS` | `1000` | F1 menu: frame cap. | M |
| `VICTORY_MENU_DLSS` | `quality` | F1 menu: DLSS mode. | M |
| `VICTORY_MENU_FRAMEGEN` | `5` | F1 menu: frame generation. | M |

Hardware reality: DLSS-G runs on **RTX 40/50 only** (HAGS on); FSR 3 FG is 2x
and, per the public fork's README, only with the Series S profile. DLSS SR and
DLSS-G do not run on the RX 9070 XT here at all, and FidelityFX's DX12 frame
generation under vkd3d/Wine is untested. `THIN`/`ASYNC_SUBMIT` do not exist in
this fork yet, so `VICTORY_FRAMEGEN` cannot be switched on even as a no-op
without that work first.

## Status

`VICTORY_CARD_AWAKE` is ported (`crates/victory-gpu/src/host/awake.rs`, off by
default, switched on in `linux-amd-16gb`). The fork's buffer-compare threshold
(`CARD_BUFFERS_MIN_KB=64`) and its title-rate pair (`TITLE_FPS=59`,
`FRAME_INTERVAL_MS=0`) were tried on 2026-11-29 and taken out: the pair made
the intro play at about 500 fps and the world measured 6-7 fps against 9.3
before it.

## What I would port first, in order

Chosen for this machine (AMD, Linux/Wine, 9.3 fps measured) and for being
measurable one at a time. None of these needs an NVIDIA card.

1. **`VICTORY_JOIN_PARTS`** — the fork's own comment measured 91 vs 111 ms a
   frame with parts prepared together; preparation is a large share of our
   frame too.
2. **`VICTORY_WC_NO_BACK` (+ `_MIN_KB`)** — their measured −5 ms a frame, and
   it removes copy-backs we do not need.
3. **`VICTORY_UPLOAD_AHEAD` + `VICTORY_SHOW_AFTER`** — moves texture uploads
   off the critical path without black pop-in.
4. **`VICTORY_SOFT_VIEWS=copies`** — their cut-freeze fix, and it removes a
   per-view cost we pay every frame.
5. **The four descriptor micro-switches** (`SYNC_IN_PLACE`, `SPANS_QUICK`,
   `SYNC_FINE`, `HEAP_SYNC_FIRST`, `HEAP_SYNC_AT_SUBMIT`) — small, isolated,
   and each shows in the per-frame numbers.
6. **`VICTORY_CARD_AWAKE`, `VICTORY_MAP_THREADS`, `VICTORY_INDIRECT_BATCH`** —
   cheap to add and safe to leave off if they do not measure.
7. **`VICTORY_TEXTURE_POOL` + `RIPE_BLOCKS=0`** and **`TEXTURE_STAGE_MS`** —
   memory-side; worth it after the submission work.

Do not copy: `HOST_WAVE=32` (NVIDIA waves), `TEXTURE_NO_WAIT=1` (AMD waits),
`RELAY=2` (our AMD notes record driver crashes), and every DLSS/FG/menu switch
until the frame-generation port is a project of its own.

The nine Fingy-only switches (`TEXTURE_HOT_START`, `TEXTURE_HASH_EVERY`,
`PREP_PIPELINE`, `PREP_HELPERS`, `SEND_THREAD`, `POOL_GIVE_UP`, `MAX_STEP_MS`,
`SHARED_TRIM`, `RESIDENT_FENCE`) have no source in the public fork, only the
comments in the launch file; they would be written from that description, not
lifted.
