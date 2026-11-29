//! Reading a run's log: frame-rate lines, world frames and their medians.

use std::path::Path;

#[derive(Clone, Default)]
pub(crate) struct LastRun {
    /// Median of the in-game frame lines (a few hundred draws or more).
    pub(crate) fps: Option<f32>,
    /// Median of menu/loading lines, kept to show what the menu runs at.
    pub(crate) menu_fps: Option<f32>,
    /// Whether any line was an in-game one (a few hundred draws or more).
    pub(crate) in_game: bool,
    pub(crate) frame: Option<f32>,
    pub(crate) copies_ms: Option<f32>,
    pub(crate) copies_mb: Option<f32>,
    pub(crate) textures_ms: Option<f32>,
    pub(crate) textures_mb: Option<f32>,
    pub(crate) gpu_ms: Option<f32>,
    pub(crate) back_ms: Option<f32>,
    pub(crate) heap_ms: Option<f32>,
    pub(crate) draws: Option<u32>,
    pub(crate) removals: u32,
    /// The one-line reason, for the Play page.
    pub(crate) crash_short: Option<String>,
    /// What the first crash of the run was, in words: the error code, the
    /// frame and memory it happened at, and the switches worth trying.
    pub(crate) crash: Option<String>,
}

pub(crate) fn crash_count(text: &str) -> u32 {
    // The same removal is repeated by the layer, the launcher and the title
    // in one second: count its code once per second, not once per line.
    let mut seen = std::collections::BTreeSet::new();
    for line in crash_lines(text) {
        let clean = strip_ansi(line);
        let at = clean.get(..19).unwrap_or("");
        let code = clean
            .split("device removed:")
            .nth(1)
            .and_then(|tail| tail.split(';').next())
            .unwrap_or("")
            .trim();
        seen.insert((at.to_string(), code.to_string()));
    }
    let cards = seen.len() as u32;
    let title = text
        .lines()
        .map(strip_ansi)
        .filter(|line| {
            line.trim_start()
                .starts_with("Nullifier: unhandled exception")
        })
        .count() as u32;
    cards.max(title)
}

/// One crash, counted once even though the log names it on several lines
/// (the layer's error, the launcher's failure line, the title's WER).
pub(crate) fn crash_lines(text: &str) -> Vec<&str> {
    text.lines()
        .map(|line| line.trim_end())
        .filter(|line| {
            let l = line.to_ascii_lowercase();
            (l.contains("error") && l.contains("host gpu device removed"))
                || l.contains("error") && l.contains("device removed")
        })
        .collect()
}

/// The last frame and memory line before a crash, for its explanation.
fn crash_context(text: &str, at: usize) -> (Option<&str>, Option<&str>) {
    let mut frame = None;
    let mut memory = None;
    for line in text[..at].lines().rev().take(400) {
        if frame.is_none() && line.contains(" ms/frame") {
            frame = Some(line);
        }
        if memory.is_none() && line.contains("private") && line.contains(" MB") {
            memory = Some(line);
        }
        if frame.is_some() && memory.is_some() {
            break;
        }
    }
    (frame, memory)
}

/// The one-line reason a crash is shown with; the long explanation is
/// behind the ? button.
pub(crate) fn explain_crash_short(text: &str) -> Option<String> {
    let line = crash_lines(text).first().map(|line| strip_ansi(line));
    if let Some(clean) = line {
        let code = clean
            .split("device removed:")
            .nth(1)
            .and_then(|tail| tail.split(';').next())
            .map(str::trim)
            .unwrap_or("unknown code");
        let ahead = clean
            .split("after ")
            .nth(1)
            .and_then(|tail| tail.split(' ').next())
            .unwrap_or("?");
        return Some(format!(
            "Graphics driver reset ({code}) after {ahead} submission(s) sent ahead."
        ));
    }
    text.lines()
        .map(strip_ansi)
        .rev()
        .find(|line| line.contains("unhandled exception") || line.contains("panicked at"))
        .map(|line| {
            let short: String = line.trim().chars().take(140).collect();
            format!("The game stopped itself: {short}")
        })
}

pub(crate) fn explain_crash(text: &str) -> Option<String> {
    let lines = crash_lines(text);
    if let Some(line) = lines.first() {
        let clean = strip_ansi(line);
        let at = text.find(line).unwrap_or(0);
        let (frame, memory) = crash_context(text, at);
        let code = clean
            .split("device removed:")
            .nth(1)
            .and_then(|tail| tail.split(';').next())
            .map(str::trim)
            .unwrap_or("unknown code");
        let ahead = clean
            .split("after ")
            .nth(1)
            .and_then(|tail| tail.split(' ').next())
            .unwrap_or("?");
        let mut out =
            format!("The graphics driver reset ({code}) after {ahead} submission(s) sent ahead.");
        if let Some(frame) = frame {
            let f = strip_ansi(frame);
            if let Some((_, rest)) = f.split_once("host: ") {
                out.push_str(&format!(
                    " The last frame line: {}.",
                    rest.chars().take(180).collect::<String>()
                ));
            }
        }
        if let Some(memory) = memory {
            let m = strip_ansi(memory);
            if let Some((_, rest)) = m.split_once("memory: ") {
                out.push_str(&format!(
                    " Memory at the time: {}.",
                    rest.chars().take(160).collect::<String>()
                ));
            }
        }
        out.push_str(" A reset is usually a driver timeout, an overclock, or a very long frame; try VICTORY_LATE_WAIT=0, a lower texture budget, and no GPU overclock.");
        return Some(out);
    }
    // A title crash rather than a card one.
    let title = text
        .lines()
        .map(strip_ansi)
        .rev()
        .find(|line| line.contains("unhandled exception") || line.contains("panicked at"));
    title.map(|line| {
        format!(
            "The game stopped itself: {}. The last pipeline and frame lines above say what was running; a shader that does not translate or a bad pointer in title memory are the usual causes.",
            line.trim()
        )
    })
}

pub(crate) fn median_fps(mut values: Vec<f32>) -> Option<f32> {
    values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    match values.len() {
        0 => None,
        n if n % 2 == 1 => Some(values[n / 2]),
        n => Some((values[n / 2 - 1] + values[n / 2]) / 2.0),
    }
}

pub(crate) fn before<'a>(text: &'a str, marker: &str) -> Option<&'a str> {
    text.split_once(marker).map(|(left, _)| left)
}

pub(crate) fn after<'a>(text: &'a str, marker: &str) -> Option<&'a str> {
    text.split_once(marker).map(|(_, right)| right)
}

pub(crate) fn first_num(text: &str) -> Option<f32> {
    text.split_whitespace()
        .next()?
        .trim_end_matches(',')
        .parse()
        .ok()
}

pub(crate) fn last_num(text: &str) -> Option<f32> {
    let token = text.split_whitespace().last()?;
    token
        .trim_matches(|c: char| !c.is_ascii_digit() && c != '.' && c != '-')
        .parse()
        .ok()
}

pub(crate) fn megabytes(text: &str) -> Option<f32> {
    let first = text.split(';').next()?;
    let at = first.find(" MB")?;
    first[..at].split_whitespace().last()?.parse().ok()
}

/// One of the title's periodic frame lines, with what says whether the world
/// is loaded: draws, texture slots still waiting and the heap pass.
pub(crate) struct WorldFrame {
    pub(crate) fps: f32,
    draws: u32,
    waiting: Option<u32>,
    heap_ms: Option<f32>,
}

pub(crate) fn world_frames(text: &str) -> Vec<WorldFrame> {
    text.lines()
        .filter_map(|line| {
            let clean = strip_ansi(line);
            let rest = after(&clean, "host: ")?;
            let fps = before(rest, " fps,")?.trim().parse::<f32>().ok()?;
            let draws = before(rest, " draws/frame")
                .and_then(last_num)
                .map(|v| v as u32)?;
            let waiting = before(rest, " waiting,")
                .and_then(last_num)
                .map(|v| v as u32);
            let heap_ms = rest
                .split_once("heap buffers ")
                .and_then(|(_, tail)| tail.split_once(" passes "))
                .and_then(|(_, tail)| before(tail, " ms"))
                .and_then(last_num);
            Some(WorldFrame {
                fps,
                draws,
                waiting,
                heap_ms,
            })
        })
        .collect()
}

/// World frames are those with 200 draws or more; menus have 13. Streaming
/// frames can have more, so the benchmark also waits for the slots waiting
/// and the heap pass to settle.
pub(crate) fn world_fps(text: &str) -> Vec<f32> {
    world_frames(text)
        .into_iter()
        .filter(world_loaded)
        .map(|f| f.fps)
        .collect()
}

pub(crate) fn world_loaded(frame: &WorldFrame) -> bool {
    frame.draws >= 200
        && frame.waiting.is_none_or(|waiting| waiting < 2_000)
        && frame.heap_ms.is_none_or(|ms| ms < 200.0)
}

/// Whether the last `want` frames are world frames whose rates are within
/// `spread` of one another (a fraction; 0.10 is 10 %). The benchmark warms up
/// until this holds, so its window starts on a scene that has stopped
/// streaming rather than on the first heavy frames after a load.
pub(crate) fn settled(frames: &[WorldFrame], want: usize, spread: f32) -> bool {
    if want == 0 || frames.len() < want {
        return false;
    }
    let tail = &frames[frames.len() - want..];
    if !tail.iter().all(world_loaded) {
        return false;
    }
    let hi = tail.iter().map(|f| f.fps).fold(0.0_f32, f32::max);
    let lo = tail.iter().map(|f| f.fps).fold(f32::INFINITY, f32::min);
    lo > 0.0 && (hi - lo) / lo <= spread
}

pub(crate) fn median(values: &mut [f32]) -> f32 {
    values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let n = values.len();
    if n == 0 {
        return 0.0;
    }
    if n.is_multiple_of(2) {
        (values[n / 2 - 1] + values[n / 2]) / 2.0
    } else {
        values[n / 2]
    }
}

pub(crate) fn percentile(values: &[f32], share: f32) -> f32 {
    if values.is_empty() {
        return 0.0;
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let at = ((sorted.len() as f32 * share) as usize).max(1) - 1;
    sorted[at.min(sorted.len() - 1)]
}

pub(crate) fn read_tail(path: &Path, max: usize) -> Option<String> {
    use std::io::{Read, Seek, SeekFrom};
    let mut file = std::fs::File::open(path).ok()?;
    let len = file.metadata().ok()?.len();
    let start = len.saturating_sub(max as u64);
    file.seek(SeekFrom::Start(start)).ok()?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).ok()?;
    let text = String::from_utf8_lossy(&bytes).into_owned();
    if start > 0 {
        // The first line is cut: drop it.
        Some(
            text.split_once('\n')
                .map(|(_, rest)| rest.to_string())
                .unwrap_or(text),
        )
    } else {
        Some(text)
    }
}

pub(crate) fn tail(text: &str, lines: usize) -> String {
    let all: Vec<&str> = text.lines().collect();
    let start = all.len().saturating_sub(lines);
    all[start..].join("\n")
}

pub(crate) fn strip_ansi(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut escape = false;
    for c in line.chars() {
        if escape {
            if c == 'm' {
                escape = false;
            }
        } else if c == '\u{1b}' {
            escape = true;
        } else {
            out.push(c);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_device_removal_is_one_crash_whatever_the_log_repeats() {
        let text = "ERROR victory_gpu::host: host GPU device removed after 1 submissions sent ahead; device removed: 0x887A0005\n\
                    Nullifier: host GPU failure: host GPU device removed after 1 submissions sent ahead; device removed: 0x887A0005\n\
                    title: device removed\n";
        assert_eq!(crash_count(text), 1);
        let words = explain_crash(text).expect("a summary");
        assert!(words.contains("0x887A0005"), "{words}");
        assert!(words.contains("driver reset"), "{words}");
        // Two removals in different seconds are two crashes.
        let later = format!("{text}ERROR 2026-11-28T20:00:02.000Z victory_gpu::host: host GPU device removed; device removed: 0x887A0005\n");
        assert_eq!(crash_count(&later), 2);
    }

    #[test]
    fn a_title_crash_is_named_as_one() {
        let text = "Nullifier: unhandled exception 0xc0000005 at ucrtbase.dll+0x171c6\n";
        assert_eq!(crash_count(text), 1);
        assert!(explain_crash(text).unwrap().contains("0xc0000005"));
    }

    #[test]
    fn the_benchmark_waits_for_streaming_to_settle() {
        let line = |fps: f32, draws: u32, waiting: u32, heap: f32| {
            format!(
                "INFO victory_gpu::host: {fps} fps, 100.0 ms/frame (1.0 preparing; 1.0 on the GPU), {draws} draws/frame, dropped 0 without a host pipeline (0 being made) and 0 indirect; heap buffers 1.0 passes {heap} ms; textures picked by index: 10 uploaded so far (10 MB), {waiting} waiting, 0 passed over unmapped\n"
            )
        };
        let streaming = line(0.6, 810, 12_599, 2_423.0);
        let settled = line(10.8, 956, 1_282, 26.0);
        assert!(
            !world_loaded(&world_frames(&streaming)[0]),
            "streaming is not loaded"
        );
        assert!(
            world_loaded(&world_frames(&settled)[0]),
            "settled world is loaded"
        );
        let menu = "INFO victory_gpu::host: 30.0 fps, 33.3 ms/frame (1.0 preparing; 0.0 on the GPU), 13 draws/frame\n";
        assert_eq!(
            world_fps(&format!("{menu}{streaming}{settled}")),
            vec![10.8]
        );
    }

    #[test]
    fn the_benchmark_starts_only_on_a_steady_window() {
        let line = |fps: f32, draws: u32| {
            format!(
                "INFO victory_gpu::host: {fps} fps, 100.0 ms/frame (1.0 preparing; 1.0 on the GPU), {draws} draws/frame, dropped 0 without a host pipeline (0 being made) and 0 indirect\n"
            )
        };
        let steady = world_frames(&format!(
            "{}{}{}",
            line(9.6, 6000),
            line(9.8, 6100),
            line(10.2, 5900)
        ));
        assert!(settled(&steady, 3, 0.10), "within 10 % of one another");
        assert!(settled(&steady, 2, 0.10), "the last two are enough");
        assert!(!settled(&steady[..2], 3, 0.10), "not enough frames yet");

        let uneven = world_frames(&format!(
            "{}{}{}",
            line(4.0, 9000),
            line(9.6, 6000),
            line(10.2, 5900)
        ));
        assert!(!settled(&uneven, 3, 0.10), "a slow frame breaks it");
        assert!(settled(&uneven, 2, 0.10), "the last two are steady");

        let menu = "INFO victory_gpu::host: 30.0 fps, 33.3 ms/frame (1.0 preparing; 0.0 on the GPU), 13 draws/frame\n";
        let with_menu = world_frames(&format!("{}{}{}", line(9.6, 6000), line(9.8, 6100), menu));
        assert!(!settled(&with_menu, 2, 0.10), "a menu frame is not world");
    }
}
