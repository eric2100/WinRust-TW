//! Signal handling stays in the main window procedure so checks and teardown share the same thread.

#[derive(Default)]
pub(super) struct Activity {
    pub recording: bool,
    pub capture: bool,
    pub editing: bool,
    pub dragging: bool,
    pub fullscreen: bool,
    pub extra_window: bool,
    pub pending_prompt: bool,
}

impl Activity {
    pub(super) fn can_exit(&self) -> bool {
        !(self.recording || self.capture || self.editing || self.dragging || self.fullscreen || self.extra_window || self.pending_prompt)
    }
}

pub(super) fn blocks_reload(class: &str, visible: bool) -> bool {
    // Pinned captures can be temporarily hidden without saving their contents.
    class == "WinRustSnipPin" || (visible && !matches!(class, "topbar_second" | "topbar_island"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_dual_bars_are_eligible_but_any_edit_or_capture_vetoes() {
        assert!(Activity::default().can_exit());
        for active in [
            Activity { recording: true, ..Default::default() },
            Activity { capture: true, ..Default::default() },
            Activity { editing: true, ..Default::default() },
            Activity { dragging: true, ..Default::default() },
            Activity { fullscreen: true, ..Default::default() },
            Activity { extra_window: true, ..Default::default() },
            Activity { pending_prompt: true, ..Default::default() },
        ] {
            assert!(!active.can_exit());
        }
    }

    #[test]
    fn visible_windows_are_busy_unless_known_companion_surfaces() {
        assert!(!blocks_reload("topbar_second", true));
        assert!(!blocks_reload("topbar_island", true));
        assert!(!blocks_reload("Shell_TrayWnd", false));
        assert!(blocks_reload("WinRustSnipPin", false));
        for class in ["", "topbar", "WinRustBarSettings", "WinRustClip", "WinRustRec", "#32770", "topbar_second_edit"] {
            assert!(blocks_reload(class, true));
        }
    }
}
