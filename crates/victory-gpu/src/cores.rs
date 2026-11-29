//! Priority of the threads a frame waits for (`VICTORY_HELPER_PRIORITY=1`;
//! off by default here, switched on by the NVIDIA profiles).
//!
//! The submitting thread runs above normal, but the helper threads it waits
//! for (the wide copy/compare pool and the submitting threads of the late
//! wait and the relay) ran at normal priority, level with the title's threads
//! and the list translators. On a six-core processor they were often not
//! running while it waited. Ported from `trustno1-coder/VIctory-NVIDIA`
//! (GPL-3.0-or-later): its A/B on an i5-12400F and RTX 3060 measured 8.6 /
//! 9.6 fps off / on, refreshes 23.1 / 17.6 ms a frame, the card idle behind
//! the submitting thread 24.7 / 13.2 ms.

use std::sync::OnceLock;

/// Whether helpers run above normal.
pub(crate) fn raised() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        std::env::var_os("VICTORY_HELPER_PRIORITY").is_some_and(|v| v == "1")
    })
}

/// A helper's priority. [`Priority::keep`] is called before each piece of
/// work; it asks the system only when the switch first matters.
pub(crate) struct Priority {
    applied: Option<bool>,
}

impl Priority {
    pub(crate) fn new() -> Self {
        let mut priority = Self { applied: None };
        priority.keep();
        priority
    }

    /// Sets this thread's priority again if the switch changed.
    pub(crate) fn keep(&mut self) {
        use windows_sys::Win32::System::Threading::{
            GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_ABOVE_NORMAL,
            THREAD_PRIORITY_NORMAL,
        };
        let on = raised();
        if self.applied == Some(on) {
            return;
        }
        let priority = if on {
            THREAD_PRIORITY_ABOVE_NORMAL
        } else {
            THREAD_PRIORITY_NORMAL
        };
        // SAFETY: our own thread.
        unsafe { SetThreadPriority(GetCurrentThread(), priority) };
        self.applied = Some(on);
    }
}

/// Raises the calling thread once, if the switch is on (the submitting
/// thread, which the title's own threads compete with).
pub(crate) fn raise_current() {
    use windows_sys::Win32::System::Threading::{
        GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_ABOVE_NORMAL,
    };
    if raised() {
        // SAFETY: our own thread.
        unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_ABOVE_NORMAL) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_switch_is_off_unless_asked() {
        // The environment is process-wide; only the parsed form is checked.
        assert!(!raised() || std::env::var_os("VICTORY_HELPER_PRIORITY").is_some());
    }
}
