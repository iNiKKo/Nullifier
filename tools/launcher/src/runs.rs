//! The local run library: one record per finished or saved run, so a past
//! run's settings and version can be looked at and shared later.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::settings::data_dir;

#[derive(Clone, Serialize, Deserialize, Default)]
pub(crate) struct RunRecord {
    /// The time it was recorded, seconds since the epoch; the id too.
    pub(crate) when: u64,
    /// FNV-1a of the raw log, so the same run is not recorded twice.
    #[serde(default)]
    pub(crate) log_sig: u64,
    pub(crate) app: String,
    pub(crate) layer: String,
    pub(crate) profile: String,
    pub(crate) game: String,
    pub(crate) hardware: String,
    pub(crate) fps: f32,
    pub(crate) frame_ms: f32,
    pub(crate) gpu_ms: f32,
    pub(crate) draws: u32,
    pub(crate) area: String,
    pub(crate) notes: String,
    pub(crate) sets: BTreeMap<String, String>,
    pub(crate) log: String,
    pub(crate) shared: bool,
}

fn path() -> Option<PathBuf> {
    data_dir().map(|d| d.join("runs.json"))
}

pub(crate) fn load() -> Vec<RunRecord> {
    path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

pub(crate) fn save(runs: &[RunRecord]) {
    let Some(path) = path() else { return };
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(text) = serde_json::to_string_pretty(runs) {
        let _ = std::fs::write(path, text);
    }
}

/// A cheap fingerprint of a log, for the duplicate check.
pub(crate) fn signature(text: &str) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for b in text.as_bytes() {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x100_0000_01b3);
    }
    h
}

/// The settings that matter in a gallery row, short enough to read.
pub(crate) fn summary(sets: &BTreeMap<String, String>) -> String {
    let mut parts = Vec::new();
    for key in [
        "VICTORY_TEXTURE_BUDGET_MB",
        "VICTORY_LATE_WAIT",
        "VICTORY_TEXTURE_NO_WAIT",
        "VICTORY_FPS_CAP",
        "VICTORY_HOST_WAVE",
        "VICTORY_AMBIENT",
    ] {
        if let Some(v) = sets.get(key) {
            parts.push(format!("{}={v}", key.trim_start_matches("VICTORY_")));
        }
    }
    if parts.is_empty() {
        "profile defaults".into()
    } else {
        parts.join(" · ")
    }
}
