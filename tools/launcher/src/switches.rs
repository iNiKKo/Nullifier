//! The `VICTORY_*` switches in words: what each one does, example values, and the
//! warnings a set of switches gives on this machine.

use std::collections::BTreeMap;

use crate::hardware::{vram_label, Hardware};
use crate::settings::Settings;

pub(crate) fn readable_value(key: &str, value: &str) -> String {
    if matches!(
        key,
        "VICTORY_VSYNC"
            | "VICTORY_TEXTURE_NO_WAIT"
            | "VICTORY_CARD_HASH_LANES"
            | "VICTORY_WIDE_BACK"
            | "VICTORY_JOIN_COPIES"
            | "VICTORY_INDIRECT_RUNS"
            | "VICTORY_INDIRECT_WINDOW"
            | "VICTORY_RELAY_QUEUE"
            | "VICTORY_SYNC_GROUPED"
            | "VICTORY_BACK_OWN_VIEW"
            | "VICTORY_ALIAS_LAZY"
            | "VICTORY_FILL_AHEAD"
            | "VICTORY_CULL_RANGES"
    ) {
        return match value {
            "1" => "on".into(),
            "0" => "off".into(),
            other => other.into(),
        };
    }
    if key.ends_with("_MB") {
        return format!("{value} MB");
    }
    if key.ends_with("_KB") {
        return format!("{value} KB");
    }
    if key.ends_with("_MS") {
        return format!("{value} ms");
    }
    value.to_string()
}

#[allow(dead_code)]
pub(crate) fn settings_summary(settings: &Settings, hardware: &Hardware) -> String {
    let mut parts: Vec<String> = settings
        .sets
        .iter()
        .map(|(key, value)| format!("{key}={value}"))
        .collect();
    parts.push(format!(
        "output={}",
        if settings.output.is_empty() {
            "native"
        } else {
            &settings.output
        }
    ));
    if settings.render_scale > 0.0 {
        parts.push(format!("render_scale={:.2}", settings.render_scale));
    }
    if settings.input_mode != "auto" {
        parts.push(format!("input={}", settings.input_mode));
    }
    if settings.mouse_look {
        parts.push("mouse_look=1".into());
        if !settings.mouse_buttons {
            parts.push("mouse_buttons=0".into());
        }
    }
    parts.push(format!("profile={}", settings.profile));
    format!(
        "{} | {} {}, {}",
        parts.join(" "),
        hardware.vendor.to_uppercase(),
        vram_label(hardware.vram_mb),
        std::env::consts::OS
    )
}

pub(crate) struct Desc {
    pub(crate) name: &'static str,
    pub(crate) plain: &'static str,
    pub(crate) safe: &'static str,
}

/// A switch's testing state, shown as a small badge beside it: green check
/// for measured and working, amber for known to do nothing, red for known
/// broken or not wired up, grey for not tested yet.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Tested {
    Works,
    NoEffect,
    Broken,
    Untested,
}

impl Tested {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Tested::Works => "tested and working",
            Tested::NoEffect => "tested: no visible or measured effect",
            Tested::Broken => "known not to work yet",
            Tested::Untested => "not tested yet",
        }
    }
}

/// The measurement state of a switch or game setting. Kept beside the
/// descriptions so the badge and the words cannot drift apart.
pub(crate) fn tested(key: &str) -> Tested {
    match key {
        // Measured in runs and shipped in a profile.
        "VICTORY_FPS_CAP"
        | "VICTORY_VSYNC"
        | "VICTORY_TEXTURE_BUDGET_MB"
        | "VICTORY_TEXTURE_QUEUE_MB"
        | "VICTORY_TEXTURE_QUEUE_MS"
        | "VICTORY_CARD_BUFFERS_MB"
        | "VICTORY_HEAP_RECHECK_EVERY"
        | "VICTORY_KEEP_VIEWS"
        | "VICTORY_TEXTURE_GUARD"
        | "VICTORY_AMBIENT"
        | "VICTORY_CARD_HASH_LANES"
        | "VICTORY_WIDE_BACK"
        | "VICTORY_LATE_WAIT"
        | "VICTORY_F16_NEAREST"
        | "VICTORY_THREAD_DISPATCH"
        | "VICTORY_THREAD_MASK"
        | "VICTORY_RENDER_SCALE"
        | "VICTORY_FRAME_INTERVAL_MS"
        | "gamma"
        | "resolution"
        | "width"
        | "height" => Tested::Works,
        // Measured to change nothing (docs/FINDINGS.md).
        "motionBlur"
        | "rtDynamicShadows"
        | "rtLODLightShadows"
        | "lodScale"
        | "grassLod"
        | "fsrQuality"
        | "asyncComputeEnabled"
        | "waterReflectionSSR"
        | "shadowParticleShadows"
        | "shadowAlphaTintedShadows"
        | "graphicsQualityPreset" => Tested::NoEffect,
        // Engine work still missing or too slow to use.
        "VICTORY_BVH_BUILDER" | "ray_tracing" | "VICTORY_RAYS" | "fsr" => Tested::Broken,
        _ => Tested::Untested,
    }
}

/// Where a switch's measured value or known risk comes from: the graphics
/// brand, the operating system, or the card's wave width. Shown under the
/// setting and in the ? window, so a value that only fits one machine is not
/// mistaken for universal advice.
pub(crate) fn applies(key: &str) -> Option<&'static str> {
    Some(match key {
        "VICTORY_ALIAS_LAZY"
        | "VICTORY_BACK_OWN_VIEW"
        | "VICTORY_SYNC_GROUPED"
        | "VICTORY_CARD_BUFFERS_MIN_KB" => "NVIDIA on Linux only",
        "VICTORY_CARD_HASH_LANES" | "VICTORY_WIDE_BACK" => "NVIDIA and AMD on Linux",
        "VICTORY_TEXTURE_NO_WAIT" => "AMD: 0 · NVIDIA: 1",
        "VICTORY_LATE_WAIT" => "AMD Linux: 0–1 · NVIDIA or Windows: 3",
        "VICTORY_HOST_WAVE" => "AMD (64 lanes); 32 for face tests",
        "VICTORY_F16_NEAREST" => "NVIDIA rounds down; AMD rounds nearest",
        "VICTORY_WATER_LIGHT" => "32-lane cards only; tiles go dark",
        "VICTORY_RELAY" | "VICTORY_RELAY_QUEUE" => "NVIDIA on Linux: 2 · AMD: driver crash",
        "VICTORY_JOIN_COPIES" => "All cards; can crash the driver",
        "VICTORY_TEXTURE_BUDGET_MB" => "AMD 16 GB: 10240 · AMD 8 GB: 6144",
        "VICTORY_TEXTURE_QUEUE_MB" | "VICTORY_TEXTURE_QUEUE_MS" => {
            "AMD Linux profiles (16 GB: 1024 MB / 1000 ms)"
        }
        "VICTORY_HEAP_RECHECK_EVERY" | "VICTORY_HEAP_RECHECK_LOOKS" => {
            "AMD Linux profiles: 8 frames / 2048 looks"
        }
        "VICTORY_BVH_BUILDER" => "All cards; AMD Linux about 1 fps",
        "VICTORY_THREAD_DISPATCH" | "VICTORY_THREAD_MASK" => "All GPUs and systems",
        "VICTORY_SKIP_PIPELINES" | "VICTORY_DUMP_REFUSED" | "VICTORY_INSPECT" => {
            "Diagnostics; all systems"
        }
        "VICTORY_FPS_CAP" | "VICTORY_VSYNC" | "VICTORY_FRAME_INTERVAL_MS" => {
            "All systems (set by Nullifier)"
        }
        "gamma" | "resolution" | "width" | "height" => "All systems (title setting)",
        "VICTORY_CARD_AWAKE" => "All systems",
        "VICTORY_HELPER_PRIORITY" => "All systems; the NVIDIA profiles set it",
        "VICTORY_TEXSPK_PASS_MS" => "All systems; the NVIDIA profiles set it",
        "VICTORY_NAN_SCRUB" => "All systems; the NVIDIA profiles set it",
        "VICTORY_WC_NO_BACK" | "VICTORY_WC_NO_BACK_MIN_KB" => "All systems",
        "VICTORY_TITLE_FPS" => "All systems; patches the title",
        "fsr" | "ray_tracing" => "Not wired up yet",
        _ => return Some("All systems"),
    })
}

/// More than the one-line description: what the switch changes, when it
/// helps, what it costs, and what a measurement showed. `None` leaves the
/// window's generic guidance.
pub(crate) fn detail(key: &str) -> Option<&'static str> {
    Some(match key {
        "VICTORY_TEXTURE_BUDGET_MB" => "This is a trigger, not a hard cap: past it the card's own free memory decides. On the RX 9070 XT a 4,096 MB cap refused new copies with 7.4 GB of VRAM still free, then shed 2.2 GB in one window and refilled - the black/textured/black cycle. 10,240 MB was stable at 11.4-11.6 fps on a 16 GB card. Never set it above the card's VRAM.",
        "VICTORY_TEXTURE_QUEUE_MB" | "VICTORY_TEXTURE_QUEUE_MS" => "These bound one frame's texture work. At 11 fps a 1,000 ms budget is about eleven frames of streaming; a lower time keeps frames even but fills a new scene more slowly. They only matter while textures are arriving; steady play is not affected.",
        "VICTORY_TEXTURE_NO_WAIT" => "Off (0) makes a draw wait for its texture, so a slot is never shown empty; on (1) shows the frame sooner and lets the texture arrive a few frames later, which is the black pop-in. On AMD the profiles set 0; the 150 s measurements were within noise on frame rate.",
        "VICTORY_HEAP_RECHECK_EVERY" => "The title rewrites texture memory in place with no descriptor write. This many frames after the last look, an uploaded texture is hashed again and re-uploaded if it changed. 32 frames is about 0.5 s at 60 fps but about 3 s at 11 fps; 4 is the aggressive comparison for flicker, 600 the cheap one.",
        "VICTORY_TEXTURE_GUARD" => "On, each texture is hashed every eighth frame (turning by address); 0 hashes every texture at every check. It is the closer comparison for a flicker that appears and disappears; the cost is a hash of the changed set.",
        "VICTORY_HEAP_RECHECK_LOOKS" => "How many due textures one look pass may take. The default 256 is less than the due count in a world frame, so a texture waits behind the queue; 2,048 takes every due look (0.3 frames late instead of 18 in the 3.41 measurements) for about 1.5 ms a frame. The AMD profiles set 2,048 with a recheck every 8 frames, which turns the 32-frame (~3 s at 11 fps) stale window into under a second.",
        "VICTORY_KEEP_VIEWS" => "A slot keeps the old view of the same texture until the new upload's submission has finished, so it cannot read zeros for a frame. 0 is the old behaviour: null at once, black for a frame or more. This does not fix a texture whose memory is simply stale; that is HEAP_RECHECK_EVERY.",
        "VICTORY_AMBIENT" => "A stand-in, not the title's rays: it estimates the light around the frame and lifts rooms the sun does not reach. 1 builds the estimate (about 0.5 if too bright); constant:<level> is a flat light and much cheaper. It does not produce ray-traced shadows or the title's probe values.",
        "VICTORY_BVH_BUILDER" => "Runs the title's own structure builder and ray walkers. With the DispatchX thread-count fix it no longer crashes in the first seconds, but it is about 1 fps and reaches the 1,023-copy title-memory cap, so it is not playable. Leave off; the real-ray path is still work in progress.",
        "VICTORY_F16_NEAREST" => "The console rounds every 16-bit float result to nearest even. Some hosts round toward zero. On, every scalar and packed f16 result is rounded the console's way, for about a dozen instructions per result; it is part of the shader cache key, so the first run retranslates.",
        "VICTORY_THREAD_DISPATCH" => "DispatchX can count threads instead of groups (flag 0x20). The host now runs ceil(threads / group size) groups; 0 restores the old x-groups behaviour for an A/B. Every DispatchX call in a measured run set the flag, including XboxBvhBuilder's DecompressHeader.",
        "VICTORY_THREAD_MASK" => "Programs without a group barrier stop the last group's surplus threads against the DispatchX thread count; 0 removes the prologue. This is the second half of the thread-count fix. It is on by default and part of the shader cache key.",
        "VICTORY_LATE_WAIT" => "How many frames may be handed to the card ahead of the last. More hides submission latency; 2 and 3 have removed the device on Linux with an AMD card, so 0 or 1 there. 3 is measured with a 16 GB NVIDIA card and is what the Windows profiles use.",
        "VICTORY_FPS_CAP" => "Nullifier's own present limit, in frames a second; 0 is unlimited. It acts after the title's frame, so it cannot make the title faster than its own clock. If the title frame interval asks for 30 fps and this asks for 60, the result is 30.",
        "VICTORY_VSYNC" => "On waits for the display's refresh at the present; Adaptive behaves as on here. It adds display latency but removes tearing. With a cap, the lower of the two wins.",
        "VICTORY_FRAME_INTERVAL_MS" => "Patches the title's own 30 fps clock. 16.667 asks for 60, 8.333 for 120, 0 for no wait. The world must reach the rate for it to matter, and the present cap still applies afterwards.",
        "VICTORY_CARD_HASH_LANES" | "VICTORY_WIDE_BACK" | "VICTORY_BACK_OWN_VIEW" | "VICTORY_ALIAS_LAZY" => "Measured with a 16 GB NVIDIA card on Linux; not measured on AMD or Windows. They change how copies are checked and sent, not what is drawn. Leave at the profile's value; use 0 one at a time only when a picture is wrong.",
        "VICTORY_SYNC_GROUPED" => "Records the changes a batch of work needs and checks them together, so the card waits once rather than once per copy. It is a speed switch: off, every copy waits on its own. The measured value is for a 16 GB NVIDIA card; leave it unset on AMD.",
        "VICTORY_PIPELINE_WAIT_ONCE" => "A host pipeline is waited for at most one budget over the run; after that its draws are dropped until it is made. This keeps a slow driver compile from stalling every frame it comes into view. Turn it off only if a pipeline must be waited for again and again.",
        "VICTORY_VIEW_GUARD" | "VICTORY_TEXTURE_SWEEP" => "Both are for a black or stale texture: the guard notices a write through another mapping of the same page, and the sweep queues a texture view whose host slot is empty. The sweep costs a pass over the heap. 0 is the comparison when a picture is wrong.",
        "VICTORY_CARD_REHASH_RUNS" => "How many times the card's copies are rehashed while a run settles. More finds a copy that changed without a descriptor write sooner; it costs hashing on the card. 0 is the cheap comparison.",
        "VICTORY_INDIRECT_WINDOW" | "VICTORY_INDIRECT_RUNS" => "How indirect draws are grouped before recording: a window or a run of them is clamped and run together. Fewer groups mean less recording work; a switch that is wrong for a title can drop or duplicate commands, so change one at a time.",
        "VICTORY_JOIN_COPIES" | "VICTORY_RELAY" | "VICTORY_RELAY_QUEUE" | "VICTORY_FILL_AHEAD" | "VICTORY_CULL_RANGES" => "Copy and queue scheduling: these join small copies, relay results beside writes, or fill ahead. Each has crashed a driver at least once in this project (the warning card names the known ones), so leave the profile's value unless a measurement is being reproduced.",
        "VICTORY_CARD_BUFFERS_MIN_MB" | "VICTORY_CARD_BUFFERS_MIN_KB" => "Which of the title's buffers get a copy in card memory: at least this size. Smaller means more copies and more traffic; larger leaves room for textures. 1 MB / 64 KiB is the measured starting point.",
        "VICTORY_WATER_LIGHT" => "The title's two tiled water-light programs. On a 32-lane host they leave whole tiles of open water dark and cost about 15 ms a frame; off drops them. On when the water's colour matters more than the dark tiles.",
        "VICTORY_LOG" => "The engine's log level: info is the normal line every five seconds, debug adds the per-shader and per-copy detail, warn/error only the problems. A debug log is much larger and slower; use it for one run when a crash needs its last lines.",
        "gamma" => "The title's own gamma. It is one of the few settings.xml values confirmed to change the picture: tests saw the image brighten and darken. 15 is the default; 1-50 is the accepted range.",
        _ => return None,
    })
}

/// What a sensible value looks like, for fields that take a bare number.
pub(crate) fn example(key: &str) -> Option<&'static str> {
    match key {
        "VICTORY_TEXTURE_BUDGET_MB" => Some("2048, 3072 or 4096 (MB)"),
        "VICTORY_TEXTURE_QUEUE_MB" => Some("192, 512 or 1024 (MB)"),
        "VICTORY_TEXTURE_QUEUE_MS" => Some("250, 750 or 1000 (ms)"),
        "VICTORY_CARD_BUFFERS_MB" => Some("256, 512, 1024 or 2048 (MB)"),
        "VICTORY_CARD_BUFFERS_MIN_MB" => Some("1 (MB)"),
        "VICTORY_CARD_BUFFERS_MIN_KB" => Some("64 (KiB): every buffer"),
        "VICTORY_SYNC_GROUPED" | "VICTORY_FILL_AHEAD" | "VICTORY_CULL_RANGES" => Some("1"),
        "VICTORY_HEAP_RECHECK_EVERY" => Some("8, 32, 300, 600 or 1200 (frames)"),
        "VICTORY_HEAP_RECHECK_LOOKS" => Some("256 or 2048 (textures a pass)"),
        "VICTORY_AMBIENT" => Some("1 for the estimate, constant:0.5 for a flat light"),
        "VICTORY_F16_NEAREST" => Some("1 = round 16-bit float results as the console does"),
        "VICTORY_LATE_WAIT" => Some("0 to 3"),
        "VICTORY_CARD_REHASH_RUNS" => Some("0, 1 or 2"),
        "VICTORY_INDIRECT_RUNS" | "VICTORY_INDIRECT_WINDOW" | "VICTORY_RELAY_QUEUE" => Some("1"),
        "VICTORY_BACK_OWN_VIEW" | "VICTORY_ALIAS_LAZY" => Some("1"),
        "VICTORY_RELAY" => Some("0, 1 or 2"),
        "VICTORY_FPS_CAP" => Some("30, 60, 120 or 0 for unlimited"),
        "VICTORY_VSYNC" => Some("1 = on"),
        "gamma" => Some("1-50; 15 is the default"),
        "graphicsQualityPreset" => Some("1 low, 2 medium, 3 high, 4 ultra; 0 is custom"),
        "hdrIntensity" => Some("0-100; 50 is the default"),
        "hdrBlackLevels" => Some("0-100; 50 is the default"),
        "hdrPeakBrightness" => Some("600-1600 nits"),
        "anisotropicFiltering" => Some("0, 4, 8 or 16"),
        "frameRateLimit" => Some("30, 60, 120, 144, 240 or 0 for unlimited"),
        "desiredFPS" => Some("30, 60 or 120"),
        "vSync" => Some("0 = off, 1 = on, 2 = adaptive"),
        "fsrQuality" => Some("0 = off, 1 = quality, 2 = balanced, 3 = performance"),
        "fsrSharpen" => Some("0.0 to 1.0 (0.2 is the default)"),
        "sharpenIntensity" => Some("0.0 to 2.0 (1.0 is the default)"),
        "lodScale" | "grassLod" => Some("1.0 is the default"),
        "texLodScale_Global" => Some("1.0 is the default"),
        "texLodScale_LOD" => Some("2.0 is the default"),
        "texLodScale_SLOD1" => Some("4.0 is the default"),
        "texLodScale_SLOD2" => Some("8.0 is the default"),
        "texLodScale_SLOD3" => Some("16.0 is the default"),
        "texLodScale_SLOD4" => Some("32.0 is the default"),
        "texLodScale_Mat_High" => Some("0.25 is the default"),
        "texLodScale_Mat_Med" => Some("0.5 is the default"),
        "texLodScale_Mat_Low" => Some("1.0 is the default"),
        "texLodScale_Buildings"
        | "texLodScale_Objects"
        | "texLodScale_HD"
        | "texLodScale_OrphanHD" => Some("1.0 is the default"),
        "vehicleLodBias" => Some("0.0 is the default"),
        "manualMipBias" => Some("0.0 is the default; negative is sharper"),
        "waterReflectionResX" => Some("128, 256, 512 or 1024"),
        "waterReflectionResY" => Some("64, 128, 256 or 512"),
        "width" => Some("1920, 2560 or 3840"),
        "height" => Some("1080, 1440 or 2160"),
        "motionBlurLimit" => Some("8, 16 or 32"),
        "motionBlurScale" => Some("0.5 to 2.0 (1.0 is the default)"),
        "maxTexUpgradesPerFrame" => Some("5 is the default"),
        "ssroSampleCount" => Some("2 or 4"),
        "vehicleHDCount" => Some("1, 2 or 4"),
        "lensFlaresScreenResDivExponent" => Some("2 is the default"),
        _ => None,
    }
}

pub(crate) const KNOWN_SWITCHES: &[(&str, &str)] = &[
    ("VICTORY_VSYNC", "0"),
    ("VICTORY_FPS_CAP", "0"),
    ("VICTORY_TEXTURE_BUDGET_MB", "4096"),
    ("VICTORY_TEXTURE_QUEUE_MB", "512"),
    ("VICTORY_TEXTURE_QUEUE_MS", "750"),
    ("VICTORY_CARD_BUFFERS_MB", "1024"),
    ("VICTORY_CARD_BUFFERS_MIN_MB", "1"),
    ("VICTORY_CARD_BUFFERS_MIN_KB", "64"),
    ("VICTORY_CARD_AWAKE", "1"),
    ("VICTORY_HELPER_PRIORITY", "1"),
    ("VICTORY_TEXSPK_PASS_MS", "8"),
    ("VICTORY_NAN_SCRUB", "1"),
    ("VICTORY_WC_NO_BACK", "1"),
    ("VICTORY_WC_NO_BACK_MIN_KB", "1024"),
    ("VICTORY_TITLE_FPS", "59"),
    ("VICTORY_SYNC_GROUPED", "1"),
    ("VICTORY_HEAP_RECHECK_EVERY", "600"),
    ("VICTORY_HEAP_RECHECK_LOOKS", "256"),
    ("VICTORY_SKIP_PIPELINES", ""),
    ("VICTORY_DUMP_REFUSED", ""),
    ("VICTORY_INSPECT", ""),
    ("VICTORY_OVERLAY", "0"),
    ("VICTORY_AMBIENT", "0"),
    ("VICTORY_F16_NEAREST", "0"),
    ("VICTORY_THREAD_DISPATCH", "1"),
    ("VICTORY_THREAD_MASK", "1"),
    ("VICTORY_BVH_BUILDER", "0"),
    ("VICTORY_TEXTURE_GUARD", "0"),
    ("VICTORY_KEEP_VIEWS", "0"),
    ("VICTORY_VIEW_GUARD", "0"),
    ("VICTORY_TEXTURE_SWEEP", "0"),
    ("VICTORY_TEXTURE_NO_WAIT", "1"),
    ("VICTORY_CARD_HASH_LANES", "1"),
    ("VICTORY_WIDE_BACK", "1"),
    ("VICTORY_BACK_OWN_VIEW", "1"),
    ("VICTORY_ALIAS_LAZY", "1"),
    ("VICTORY_CARD_REHASH_RUNS", "1"),
    ("VICTORY_INDIRECT_WINDOW", "1"),
    ("VICTORY_INDIRECT_RUNS", "1"),
    ("VICTORY_JOIN_COPIES", "1"),
    ("VICTORY_RELAY", "2"),
    ("VICTORY_RELAY_QUEUE", "1"),
    ("VICTORY_FILL_AHEAD", "1"),
    ("VICTORY_CULL_RANGES", "1"),
    ("VICTORY_LATE_WAIT", "1"),
    ("VICTORY_LOG", "info"),
    ("VICTORY_WATER_LIGHT", "1"),
    ("VICTORY_FRAME_INTERVAL_MS", "16.667"),
    ("VICTORY_PIPELINE_WAIT_ONCE", "0"),
    ("VICTORY_HOST_WAVE", "32"),
];

pub(crate) fn describe(key: &str) -> Option<Desc> {
    let d = |name, plain, safe| Some(Desc { name, plain, safe });
    match key {
        "VICTORY_TEXTURE_BUDGET_MB" => d(
            "Texture memory budget",
            "Texture data kept on the card. Higher looks sharper in motion; lower leaves room for other apps.",
            "2048–4096 MB on a 16 GB card. Never more than your card's VRAM.",
        ),
        "VICTORY_TEXTURE_QUEUE_MB" => d(
            "Texture data per frame",
            "How much texture data one frame may bring in. More fills a new scene's textures sooner; a frame that brings in more takes longer.",
            "Unset is 192 MB. 1024 with a 16 GB AMD card on Linux (linux-amd-16gb), 512 with a smaller one (linux-amd-8gb).",
        ),
        "VICTORY_TEXTURE_QUEUE_MS" => d(
            "Texture time per frame",
            "How long one frame may spend bringing textures in. More fills a new scene's textures sooner; such a frame takes that much longer.",
            "Unset is 250 ms. 1000 with a 16 GB AMD card on Linux (linux-amd-16gb), 750 with a smaller one (linux-amd-8gb).",
        ),
        "VICTORY_CARD_BUFFERS_MB" => d(
            "World memory kept on the card",
            "The game's working memory mirrored on the card. Too much competes with textures.",
            "512 MB measured best on 16 GB; 256 MB on an 8 GB card.",
        ),
        "VICTORY_CARD_BUFFERS_MIN_KB" => d(
            "Smallest buffer kept on the card",
            "The game's buffers of this size or more (in KiB) have their copy in the card's memory. 64 puts every buffer there, which keeps small counters that shaders add to off the link between the PC and the card.",
            "64 on a 16 GB NVIDIA card on Linux (linux-nvidia-16gb), with World memory kept on the card at 2048 MB. Leave it unset elsewhere.",
        ),
        "VICTORY_WC_NO_BACK" | "VICTORY_WC_NO_BACK_MIN_KB" => d(
            "Leave big write-combined results on the card",
            "The title's write-combined buffers are ones its CPU writes and does not read. Shader results in copies of a megabyte or more stay on the card instead of being compared, fetched and merged back into title memory every frame; small results (exposure and the like) still come back.",
            "On (1) with the cutoff at 1024 KiB on a 16 GB card. Turn it off if the picture goes dark or stale: small results the title reads back are the risk.",
        ),
        "VICTORY_TEXSPK_PASS_MS" => d(
            "Texture work per frame",
            "Milliseconds a frame's runs of the texture pass take together. Past it the rest of the textures wait for the next frame, so a heavy frame does not carry all of one scene's uploads at once.",
            "8 on the NVIDIA profiles, as in the fork's launcher. Unset: one pass may spend VICTORY_TEXTURE_QUEUE_MS.",
        ),
        "VICTORY_NAN_SCRUB" => d(
            "Scrub NaN colours",
            "A colour a pixel shader writes is 0 where it is NaN or an infinity, so one bad value does not spread through the title's bloom, blur and temporal upscaler into black patches that stay in its history. Not what the console does: a switch.",
            "On the NVIDIA profiles, as in the fork (black blobs on faces and in the air there).",
        ),
        "VICTORY_HELPER_PRIORITY" => d(
            "Raise the helper threads",
            "The threads a frame waits for (the wide copy/compare pool, the late-wait and relay threads) run above normal priority, ahead of the title's threads and the list translators, so they are running when the submitting thread waits for them.",
            "On in the NVIDIA profiles: the fork measured 8.6 to 9.6 fps and the card idle behind the submitting thread 24.7 to 13.2 ms on an i5-12400F and RTX 3060. Off elsewhere.",
        ),
        "VICTORY_CARD_AWAKE" => d(
            "Keep the card's clocks up",
            "While a frame is split into many submissions, the card stands idle for a millisecond or two between them and the driver lowers its clocks; the next submission then starts slow. This sends a small compute count over and over on the card's compute queue so it is never idle.",
            "Off by default. 1 turns it on; \"turns\" switches it on and off every 20 seconds to compare in one run. It is skipped in menus and frames with fewer than eight submissions.",
        ),
        "VICTORY_TITLE_FPS" => d(
            "Frame rate the title is told",
            "The game's own limiter is given this rate (and its shortest timer step follows it), instead of its 30 frames a second. With our own wait off (VICTORY_FRAME_INTERVAL_MS=0) a frame no longer waits for the next 33.3 ms tick.",
            "59 when the cap is lifted, as in the measured Series S sets; leave unset to keep the title's own rate.",
        ),
        "VICTORY_WINDOW_KB" | "VICTORY_WINDOW_TAILS" => d(
            "Memory window size",
            "Copies of title memory the title never named a length for are cut into windows on this grid (a power of two, at least 64 KiB); with tails on, a window begins at the ask rather than at the line below it. Smaller windows copy less memory nothing asked for, at the cost of more windows.",
            "1,024 KiB with tails on the measured sets (4,096 without the switch). Leave unset for the default.",
        ),
        "VICTORY_SYNC_GROUPED" => d(
            "Grouped updates of the card's copies",
            "The changes sent to the card's copies before each batch of work are recorded together and then checked together, so the card waits once and not once for each copy.",
            "On with a 16 GB NVIDIA card on Linux (linux-nvidia-16gb). Not measured elsewhere.",
        ),
        "VICTORY_PIPELINE_WAIT_ONCE" => d(
            "Wait once for a pipeline",
            "A host pipeline is waited for at most one budget over the whole run, not one budget every frame. After that its draws are dropped until it is made. Prevents a slow driver compile from stalling every frame it is in view.",
            "On. Turn it off only if a pipeline must be waited for again and again.",
        ),
        "VICTORY_HOST_WAVE" => d(
            "Host wave width",
            "Run shaders at 32 or 64 lanes even if the card allows both. 32 on a 64-lane card puts every console wave64 program in two host halves: exact for the face network, slower.",
            "32 or 64. Leave it unset for the card's maximum.",
        ),
        "VICTORY_WATER_LIGHT" => d(
            "Water's tiled light",
            "The title's two tiled water-light programs. On a 32-lane host they leave whole tiles of open water dark and cost about 15 ms a frame; off (the default) drops them.",
            "Off. Turn it on to compare; the water is greener but has dark blocks.",
        ),
        "VICTORY_FRAME_INTERVAL_MS" => d(
            "Title frame rate",
            "Patches the title's own 30 fps setting and makes Nullifier's frame clock follow it. Off leaves the title at 30.",
            "16.667 (60 fps), 8.333 (120), 6.944 (144), 0 (no wait). The world must reach the rate to see a difference.",
        ),
        "VICTORY_CARD_BUFFERS_MIN_MB" => d(
            "Smallest buffer kept on the card",
            "Buffers at least this large are mirrored in card memory.",
            "1 MB. Leave it.",
        ),
        "VICTORY_LATE_WAIT" => d(
            "Frames prepared ahead",
            "Frames handed to the card ahead of the last. 2 and above can crash on Linux with an AMD card.",
            "0 or 1 with an AMD card on Linux. 3 is measured with a 16 GB NVIDIA card on Linux (linux-nvidia-16gb), and is what the Windows profiles set.",
        ),
        "VICTORY_TEXTURE_NO_WAIT" => d(
            "Do not wait for textures",
            "Show a frame without waiting for a texture upload. Faster; a texture can be black until it arrives. Off waits, which is slower but has no black pop-in.",
            "On. Turn it off only if textures look wrong.",
        ),
        "VICTORY_THREAD_DISPATCH" => d(
            "DispatchX counts threads",
            "Some console dispatches give a total thread count, not a group count. This runs the right number of groups; 0 is the old, 64-times-too-many behaviour for an A/B.",
            "On. 0 only to reproduce the old result.",
        ),
        "VICTORY_THREAD_MASK" => d(
            "Stop a dispatch's surplus threads",
            "The last group of a thread-count dispatch stops the threads past the count, as the console does. 0 removes the guard for an A/B.",
            "On. 0 only with THREAD_DISPATCH=0.",
        ),
        "fsr" => d(
            "FSR upscaling",
            "The title's own FSR files are separate from the engine; nothing in Nullifier applies this yet.",
            "Not available; leave off.",
        ),
        "ray_tracing" => d(
            "Ray-traced light",
            "Runs the title's structure builder and ray walkers. The builder no longer crashes in its first seconds, but it is about 1 fps and runs out of title-memory copies, so it is not playable.",
            "Not available for play yet; leave off.",
        ),
        "VICTORY_BVH_BUILDER" => d(
            "The title's own ray-tracing builder",
            "Builds the structures the title's ray walkers read. It no longer crashes after the DispatchX thread-count fix, but it is about 1 fps and runs out of the 1,023 title-memory copies, so it is not playable. Off.",
            "0. 1 only to measure the builder; expect about a frame a second.",
        ),
        "VICTORY_F16_NEAREST" => d(
            "Round 16-bit floats like the console",
            "The console rounds every 16-bit float result to nearest even; the host's conversion may round toward zero (NVIDIA's does). On, every f16 result (scalar and packed) is rounded exactly as the console's is, at about a dozen instructions per result.",
            "Off. Turn it on to compare a face or clothing defect that only one card shows.",
        ),
        "VICTORY_AMBIENT" => d(
            "Indirect light without rays",
            "Estimates the light around from the frame and lifts rooms the sun does not reach; without it those rooms are black. constant:<level> is a flat light instead of the estimate.",
            "1 is the estimate (about 0.5 if it is too bright); constant:0.5 the flat light; 0 off.",
        ),
        "VICTORY_OVERLAY" => d(
            "Engine overlay",
            "The engine's own always-on-top overlay: frame rate and time, GPU/copy/texture split, draws, VRAM, RAM, CPU cores and a frame-time graph. F10 shows or hides it. It is a Win32 window, so it works on Windows and under Wine; MangoHud is an extra Linux layer.",
            "0 or 1; the launcher sets 1 with the overlay switch.",
        ),
        "VICTORY_INSPECT" => d(
            "Log a shader's bound views",
            "A 16-digit shader hash; the first time that program is bound, its table descriptors and root views are logged (format, stride, address). Diagnostics only.",
            "Empty. The haddr from the 'shader translated' line.",
        ),
        "VICTORY_DUMP_REFUSED" => d(
            "Save shaders that do not translate",
            "A folder; each shader the translator refuses is written there as <hash>.<stage>.cdxil, for offline work. Diagnostics only.",
            "Empty. Set a folder and play until the bad draw.",
        ),
        "VICTORY_SKIP_PIPELINES" => d(
            "Skip pipelines by shader hash",
            "A comma-separated list of 16-digit shader hashes; every pipeline containing one is dropped for the run. A diagnostic to take one pass out of the picture, not a play setting.",
            "Empty. The Tools page has a button for the skin-SSS set.",
        ),
        "VICTORY_HEAP_RECHECK_LOOKS" => d(
            "Textures looked at per pass",
            "How many due textures one pass may check. 256 leaves some waiting behind the queue; 2,048 takes every due look for about 1.5 ms a frame.",
            "256 default; 2048 with a recheck every 8 frames (the AMD profiles).",
        ),
        "VICTORY_HEAP_RECHECK_EVERY" => d(
            "Look at streamed textures again",
            "An uploaded texture is checked for a few frames after loading, then not again. This keeps checking every N frames, so a texture the title rewrites later does not stay black or wrong. Costs a hash of those textures.",
            "600 is once every ~10 s at 60 fps. Unset is off. Higher is cheaper, lower catches a change sooner.",
        ),
        "VICTORY_TEXTURE_GUARD" => d(
            "Check every texture every frame",
            "Textures in the title's own memory are guarded and hashed only every eighth frame, so a write the guard misses can show a picture up to eight frames old. 0 hashes each at every check: slower, and the closer comparison when textures flicker.",
            "Leave it unset. 0 is the comparison for flickering or black textures.",
        ),
        "VICTORY_KEEP_VIEWS" => d(
            "Keep a texture's old view while it sharpens",
            "A slot keeps showing the old view of a streamed texture until the new one is made, instead of going black for a frame. 0 makes it black at once.",
            "On. 0 is the comparison.",
        ),
        "VICTORY_VIEW_GUARD" => d(
            "Guard every view of a shared page",
            "A write through another address of the same physical page is seen. 0 leaves those writes unseen.",
            "On.",
        ),
        "VICTORY_TEXTURE_SWEEP" => d(
            "Look for black texture slots",
            "Goes over the title's texture views and queues those whose host slot is empty, so a texture that nothing wrote again is not black for the rest of the run. 0 turns it off.",
            "On. 0 is the comparison.",
        ),
        "VICTORY_CARD_HASH_LANES" => d(
            "Faster card checks",
            "Check card copies with a team of threads. Without it the check is the largest thing on the card.",
            "On. 4.45 -> 6.6 fps here, no crashes.",
        ),
        "VICTORY_WIDE_BACK" => d(
            "Copy results back in whole ranges",
            "Copy shader results back in whole ranges instead of small pieces.",
            "On.",
        ),
        "VICTORY_BACK_OWN_VIEW" => d(
            "Copy results back through a view of our own",
            "Shader results go back to the title's memory through a view of the layer's own, so they are not sent up to the card again.",
            "On with a 16 GB NVIDIA card on Linux (linux-nvidia-16gb). Not measured elsewhere.",
        ),
        "VICTORY_ALIAS_LAZY" => d(
            "Guard only the views that are written",
            "A write through one view of a guarded page leaves the page's other views read-only until they are written too.",
            "On with a 16 GB NVIDIA card on Linux (linux-nvidia-16gb). Not measured elsewhere.",
        ),
        "VICTORY_CARD_REHASH_RUNS" => d(
            "Re-check only changed ranges",
            "Only re-check card copies that changed.",
            "On is safe; the effect is small.",
        ),
        "VICTORY_INDIRECT_WINDOW" => d(
            "Batch indirect draws",
            "Handle many draw records in windows. Measured about 25% faster here.",
            "On.",
        ),
        "VICTORY_INDIRECT_RUNS" => d(
            "Batch single draw records",
            "One pass per run of single draw records. Measured about 18% faster here.",
            "On.",
        ),
        "VICTORY_JOIN_COPIES" => d(
            "Join neighbouring copies",
            "Send adjacent copies as one. Has crashed the driver before.",
            "Off unless you are testing.",
        ),
        "VICTORY_RELAY" => d(
            "Hand results back beside writes",
            "Hand results back beside writes. 2 is faster but has crashed before.",
            "0, or 2 if your machine stays stable with it.",
        ),
        "VICTORY_RELAY_QUEUE" => d(
            "A queue of its own for handed-back results",
            "With Relay on, results are fetched on a copy queue of their own, so they do not wait behind the next frame's work.",
            "On with Relay 2 on a 16 GB NVIDIA card on Linux (linux-nvidia-16gb). It does nothing with Relay 0.",
        ),
        "VICTORY_FILL_AHEAD" => d(
            "Constants read without waiting",
            "With frames prepared ahead, the constants of a draw are read without waiting for the card to finish earlier work. A check compares afterwards; if it ever finds a difference it says so in the log and waits again for the rest of the run.",
            "On with a 16 GB NVIDIA card on Linux (linux-nvidia-16gb). It does nothing with Frames prepared ahead at 0.",
        ),
        "VICTORY_CULL_RANGES" => d(
            "Culling writes narrowed",
            "The game's culling programs may write anywhere in its largest buffer, so other work on that buffer waited for them. With this on, the layer reads from the game's own records which parts they write, and only those parts wait.",
            "On with a 16 GB NVIDIA card on Linux (linux-nvidia-16gb). It applies to the culling programs the layer knows and does nothing for any other.",
        ),
        "VICTORY_VSYNC" => d(
            "V-Sync",
            "Wait for the display. Removes tearing, adds a little delay.",
            "Off unless you see tearing; it matters most above 30 fps.",
        ),
        "VICTORY_FPS_CAP" => d(
            "Frame rate limit",
            "Hold the game under this rate. 0 is unlimited; lower limits steady heat and noise.",
            "0 (off), 60, 120 or 144. Below 30 the picture feels heavy.",
        ),
        "VICTORY_LOG" => d(
            "Log detail",
            "How much is written to the log. More detail is slower.",
            "info for play; warn if you want quiet.",
        ),
        _ => None,
    }
}

pub(crate) fn setting_value(sets: &BTreeMap<String, String>, key: &str) -> Option<u32> {
    sets.get(key).and_then(|v| v.trim().parse().ok())
}

/// Values that cannot do what the player expects on this machine.
pub(crate) fn warnings(settings: &Settings, hw: &Hardware) -> Vec<String> {
    let sets = &settings.sets;
    let vram = hw.vram_mb;
    let mut out = Vec::new();
    if let Some(warning) = ultrawide_warning(&settings.output) {
        out.push(warning);
    }
    if let Some(budget) = setting_value(sets, "VICTORY_TEXTURE_BUDGET_MB") {
        if budget == 0 {
            out.push(
                "Texture budget is 0: no texture can be copied, the world will stay untextured."
                    .into(),
            );
        } else if vram > 0 && budget > vram {
            out.push(format!(
                "Texture budget is {budget} MB, more than your card's {vram} MB. It spills into system memory and can stall or fail."
            ));
        } else if budget < 1024 {
            out.push("Texture budget below 1024 MB: textures may arrive late or stay black. 2048 MB or more is safer.".into());
        }
    }
    if let Some(buffers) = setting_value(sets, "VICTORY_CARD_BUFFERS_MB") {
        if vram > 0 && buffers > vram / 2 {
            out.push(format!(
                "World memory on the card is {buffers} MB, over half of your {vram} MB. Textures will have little room left."
            ));
        }
    }
    if let Some(late) = setting_value(sets, "VICTORY_LATE_WAIT") {
        // On Linux with an AMD card (RADV) 2 and 3 remove the device within
        // minutes. With an NVIDIA card 3 is the measured value of the
        // linux-nvidia-16gb profile (docs/FORK.md), and the Windows
        // profiles set 3.
        if late >= 2 && !cfg!(windows) && hw.vendor != "nvidia" {
            out.push("Frames prepared ahead is 2 or more: this is known to remove the device on Linux with an AMD card. Use 0 or 1.".into());
        }
    }
    // Switches that are diagnostics or comparisons, not defaults: a user
    // who set one during an experiment keeps it in the saved set, and then
    // wonders why the default fix does not show.
    if sets.get("VICTORY_KEEP_VIEWS").is_some_and(|v| v == "0") {
        out.push("The old-view hold is OFF: a streamed texture can show black for a frame while its upload lands. This is the comparison, not the default; remove the switch to turn the hold on.".into());
    }
    if sets.contains_key("VICTORY_HOST_WAVE") {
        out.push(format!(
            "VICTORY_HOST_WAVE={} overrides the card's own wave width. 32 is a diagnostic for the face network (two 32-lane halves); remove it to run the card's natural width.",
            sets["VICTORY_HOST_WAVE"]
        ));
    }
    if sets
        .get("VICTORY_TEXTURE_NO_WAIT")
        .is_some_and(|v| v == "1")
        && hw.vendor != "nvidia"
    {
        out.push("Textures do not wait for their upload: a frame can show a texture black until it arrives. The AMD profiles set VICTORY_TEXTURE_NO_WAIT=0.".into());
    }
    if sets.get("VICTORY_TEXTURE_GUARD").is_some_and(|v| v == "0") {
        out.push("Every uploaded texture is hashed at every check: the close comparison for flicker, not the normal profile. Remove it when the flicker is gone.".into());
    }
    if let Some(every) = setting_value(sets, "VICTORY_HEAP_RECHECK_EVERY") {
        if every < 8 {
            out.push(format!("Textures are rechecked every {every} frames: this is a diagnostic, and the hashing costs a frame every pass. The AMD profiles use 8 with 2,048 looks."));
        }
    }
    if sets
        .get("VICTORY_SKIP_PIPELINES")
        .is_some_and(|v| v.contains("e3730d3d043e0d90"))
    {
        out.push("The skin-SSS passes are skipped: the material still samples their buffers, and one run with this set lost the device. Use it for a single comparison, not for play.".into());
    }
    if sets.contains_key("VICTORY_JOIN_COPIES") {
        out.push(
            "Joined copies can crash the graphics driver; it did before on this project.".into(),
        );
    }
    // With an NVIDIA card on Linux, 2 is the measured value of the
    // linux-nvidia-16gb profile, together with VICTORY_RELAY_QUEUE=1
    // (docs/FORK.md).
    if setting_value(sets, "VICTORY_RELAY") == Some(2) && !cfg!(windows) && hw.vendor != "nvidia" {
        out.push(
            "Relay 2 has crashed the driver before on Linux. If a run dies, set it to 0.".into(),
        );
    }
    // Two limits that both act on the same present: the lower wins, and a
    // user who sets one and forgets the other sees "nothing happened".
    let cap = setting_value(sets, "VICTORY_FPS_CAP").unwrap_or(0);
    let title_ms = sets
        .get("VICTORY_FRAME_INTERVAL_MS")
        .and_then(|v| v.parse::<f32>().ok());
    if cap > 0 {
        if let Some(ms) = title_ms {
            if ms > 0.0 {
                let title_fps = 1000.0 / ms;
                if title_fps > cap as f32 + 0.5 {
                    out.push(format!(
                        "The title asks for {title_fps:.0} fps but Nullifier's frame cap is {cap}: the cap wins, so the game will run at {cap}. Raise the cap or clear it."
                    ));
                }
            }
        }
    }
    if sets.get("VICTORY_VSYNC").is_some_and(|v| v != "0") && cap > 0 {
        out.push(format!("V-Sync is on and the frame cap is {cap}: both wait on the display, so the lower limit is what you see."));
    }
    // The two light paths are not additive.
    let builder = sets.get("VICTORY_BVH_BUILDER").is_some_and(|v| v == "1");
    let ambient = sets.get("VICTORY_AMBIENT").is_some_and(|v| v != "0");
    if builder && ambient {
        out.push("The ray-tracing builder and the indirect-light stand-in are both on: the stand-in is meant to replace the missing rays, not to add to them. Use one.".into());
    }
    if builder
        && (sets
            .get("VICTORY_THREAD_DISPATCH")
            .is_some_and(|v| v == "0")
            || sets.get("VICTORY_THREAD_MASK").is_some_and(|v| v == "0"))
    {
        out.push("The ray-tracing builder with the DispatchX thread fix turned off is the configuration that crashed 1-3 s after the builder started. Turn both thread switches back on or leave the builder off.".into());
    }
    // The card's budget is shared by the two pools.
    if let (Some(budget), Some(buffers)) = (
        setting_value(sets, "VICTORY_TEXTURE_BUDGET_MB"),
        setting_value(sets, "VICTORY_CARD_BUFFERS_MB"),
    ) {
        if vram > 0 && budget + buffers > vram {
            out.push(format!(
                "Texture budget {budget} MB + world memory {buffers} MB is {} MB, more than your card's {vram} MB before the title's own targets. Lower one of them.",
                budget + buffers
            ));
        }
    }
    for key in sets.keys() {
        if key.starts_with("VICTORY_") && describe(key).is_none() {
            out.push(format!(
                "{key} is not a switch this build knows; it will be ignored."
            ));
        }
    }
    out
}

/// The frame rate the two controls together allow, in words, so a user can
/// see which one is actually in charge.
pub(crate) fn effective_limit(settings: &Settings) -> String {
    let cap = settings
        .sets
        .get("VICTORY_FPS_CAP")
        .and_then(|v| v.parse::<u32>().ok())
        .unwrap_or(0);
    let title = settings
        .sets
        .get("VICTORY_FRAME_INTERVAL_MS")
        .and_then(|v| v.parse::<f32>().ok())
        .filter(|ms| *ms > 0.0)
        .map(|ms| 1000.0 / ms)
        .unwrap_or(30.0);
    match cap {
        0 => format!("{title:.0} fps from the title's clock; no Nullifier cap"),
        cap if title > cap as f32 + 0.5 => {
            format!("{cap} fps: the Nullifier cap is lower than the title's {title:.0}")
        }
        _ => format!("{title:.0} fps: the title's clock is the lower limit"),
    }
}

/// The warning for an output wider than 16:9, if that is what is asked for.
fn ultrawide_warning(output: &str) -> Option<String> {
    is_ultrawide(output).then(|| {
        format!(
            "Output {} is wider than 16:9: the world fills the screen and the camera shows more sideways, but the title's HUD is laid out for 16:9, so some menu labels overlap (seen at 3440x1440). 16:9 keeps the authored framing; see docs/FINDINGS.md F.1.",
            output.trim()
        )
    })
}

/// Whether `output` asks for a screen wider than 16:9. The title's own modes
/// are all 16:9; the ultrawide sizes and any custom wider one are not.
fn is_ultrawide(output: &str) -> bool {
    let Some((w, h)) = output.trim().split_once(['x', 'X']) else {
        return false;
    };
    let (Ok(w), Ok(h)) = (w.trim().parse::<u32>(), h.trim().parse::<u32>()) else {
        return false;
    };
    h > 0 && u64::from(w) * 9 > u64::from(h) * 16
}

#[cfg(test)]
mod tests {
    use super::{describe, is_ultrawide, ultrawide_warning};
    use std::path::Path;

    #[test]
    fn a_wider_than_16_9_output_is_ultrawide() {
        assert!(is_ultrawide("3440x1440"));
        assert!(is_ultrawide("2560x1080"));
        assert!(is_ultrawide("3840x1080"));
        assert!(is_ultrawide("5120x1440"));
        assert!(is_ultrawide(" 3440X1440 "));
        assert!(!is_ultrawide("2560x1440"));
        assert!(!is_ultrawide("3840x2160"));
        assert!(!is_ultrawide(""));
        assert!(!is_ultrawide("custom"));
        assert!(!is_ultrawide("3440x0"));
        // Narrower than 16:9 is not what the warning is about.
        assert!(!is_ultrawide("1920x1200"));
    }

    #[test]
    fn the_ultrawide_warning_names_the_size() {
        let w = ultrawide_warning("3440x1440").expect("a warning");
        assert!(w.contains("3440x1440"), "{w}");
        assert!(w.contains("HUD"), "{w}");
        assert!(ultrawide_warning("2560x1440").is_none());
    }

    /// Every `VICTORY_` switch that a profile of `launcher/profiles.json`
    /// sets has a description. One without is reported on the Play and
    /// Rendering pages as "not a switch this build knows; it will be
    /// ignored", which is not true of a switch that a profile sets.
    #[test]
    fn every_switch_a_profile_sets_is_described() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let profiles = crate::profiles::profiles(&root);
        assert!(!profiles.is_empty(), "launcher/profiles.json was not read");
        let mut missing: Vec<&str> = profiles
            .iter()
            .flat_map(|p| p.sets.keys())
            .map(String::as_str)
            .filter(|key| key.starts_with("VICTORY_") && describe(key).is_none())
            .collect();
        missing.sort_unstable();
        missing.dedup();
        assert!(missing.is_empty(), "no description for {missing:?}");
    }
}
