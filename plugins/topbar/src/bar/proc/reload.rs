//! The updater can ask the main bar to close. No user-interface privilege isolation exception:
//! an unelevated process cannot use this message to close an elevated bar.
use super::*;

pub(super) fn message() -> u32 {
    static MSG: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *MSG.get_or_init(|| unsafe { RegisterWindowMessageW(wide("WinRust.TW.ReloadIfIdle.v1").as_ptr()) })
}

// Returning zero for any other panel also makes an enumeration error a veto.
unsafe extern "system" fn passive(hwnd: HWND, main: LPARAM) -> i32 {
    if hwnd == main as HWND || pid_of(hwnd) != std::process::id() { return 1; }
    let mut name = [0u16; 128];
    let n = GetClassNameW(hwnd, name.as_mut_ptr(), name.len() as i32);
    if n <= 0 { return 0; }
    let class = String::from_utf16_lossy(&name[..n as usize]);
    i32::from(!idle::blocks_reload(&class, IsWindowVisible(hwnd) != 0))
}

pub(super) unsafe fn exit_if_idle(hwnd: HWND, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if wp != 0 || lp != 0 || BAR.load(Relaxed) != hwnd as isize || IsWindowVisible(hwnd) == 0 || GetForegroundWindow().is_null() {
        return 0;
    }
    let mut gui: GUITHREADINFO = zeroed();
    gui.cbSize = size_of::<GUITHREADINFO>() as u32;
    if GetGUIThreadInfo(GetWindowThreadProcessId(hwnd, null_mut()), &mut gui) == 0
        || gui.flags & (GUI_INMENUMODE | GUI_INMOVESIZE | GUI_POPUPMENUMODE | GUI_SYSTEMMENUMODE) != 0 {
        return 0;
    }
    let activity = idle::Activity {
        fullscreen: FULLSCREEN.load(Relaxed) || i18n::install::is_fullscreen_or_busy(),
        extra_window: EnumWindows(Some(passive), hwnd as LPARAM) == 0,
        editing: fly::any_open() || settings::is_open() || hist::is_open(),
        pending_prompt: !agent::AGENT.try_lock().is_ok_and(|state| state.card.is_none()),
        dragging: !GetCapture().is_null() || drop_target::drag_active()
            || [VK_LBUTTON, VK_RBUTTON, VK_MBUTTON].iter().any(|&key| GetAsyncKeyState(key as i32) < 0),
        recording: rec::running(),
        capture: clip::running(),
    };
    finish(hwnd, activity)
}

unsafe fn finish(hwnd: HWND, activity: idle::Activity) -> LRESULT {
    // Use normal WM_DESTROY cleanup, which releases the secondary bars and restores the work area.
    if activity.can_exit() && DestroyWindow(hwnd) != 0 { 0x5752 } else { 0 }
}

/// Settings asks a running bar to refresh its options without exiting.
pub(super) unsafe fn bar_options(hwnd: HWND, hint: usize) {
    let motion_before = winrust_common::motion::enabled();
    winrust_common::motion::refresh();
    let motion_after = winrust_common::motion::enabled();
    let motion_changed = motion_before != motion_after;
    let rd = |f: &str| std::fs::read_to_string(options::appdata_file(f)).ok().and_then(|s| s.trim().parse::<u32>().ok());
    let raw = OPTS.map(|(_, f)| rd(f));
    let mut next = raw.map(|v| v.unwrap_or(0));
    next[Opt::IslandRest as usize] = raw[Opt::IslandRest as usize].or_else(|| raw[Opt::IslandSlim as usize].filter(|&v| v != 0).map(|_| 0)).or_else(|| raw[Opt::IslandKeepOpen as usize].filter(|&v| v != 0).map(|_| 2)).unwrap_or(0);
    next[Opt::Attention as usize] = attention::Mode::from_opt(next[Opt::Attention as usize]) as u32;
    let vals = options::opt_vals();
    let old = std::array::from_fn::<u32, { OPTS.len() }, _>(|i| vals[i].swap(next[i], Relaxed));
    let diff = |o: Opt| old[o as usize] != next[o as usize];
    let clock_changed = settings::clock_format::reload();
    if clock_changed { clear_clock_prefs(); }
    let start_icon_changed = paint::start_icon::reload(); snap::reload_stick(); tiler::reload();
    if diff(Opt::Attention) { PostMessageW(hwnd, ATTENTION_CHANGED, 0, 0); }
    if diff(Opt::DimIdle) || diff(Opt::DimStrength) || diff(Opt::DimDelay) { PostMessageW(hwnd, DIM_CHANGED, 0, 0); }
    if diff(Opt::NoStartPins) { fly::pinned_page_option_changed(); }
    if diff(Opt::NoStartSearch) || diff(Opt::NoStartPins) || diff(Opt::HideStartPower) { fly::preview_start_settings(); }
    if diff(Opt::StartAll) { crate::shared::spawn(fly::load_apps); }
    if diff(Opt::StartRecent) && next[Opt::StartRecent as usize] == 0 { fly::clear_windows_recent(); }
    if diff(Opt::NoEmoji) && next[Opt::NoEmoji as usize] != 0 { emoji::close(); }
    if diff(Opt::NoDeviceBattery) { devbat::on_opt_change(next[Opt::NoDeviceBattery as usize] != 0); }
    if diff(Opt::CpuWidget) || diff(Opt::MemWidget) || diff(Opt::GpuWidget) || diff(Opt::VramWidget) || diff(Opt::NetWidget) || diff(Opt::CompactStats) { widgets::poll(); }
    if diff(Opt::AppIconPx) || diff(Opt::IconHover) { reload_icons(); }
    let moved = barmon::apply(); // another monitor for the main bar
    if moved { apply_main_scale(main_bar_scale()); refresh_windows(); }
    if hint == 1 { island::preview_size(next[Opt::IslandAlertSize as usize]); } else { island::update(); }
    if diff(Opt::NeverCombine) || diff(Opt::SideTitles) || diff(Opt::AppIconPx) || diff(Opt::JoinCopies) { refresh_buttons(); }
    if diff(Opt::NotifySide) || diff(Opt::NoToasts) || diff(Opt::FloatDock) { notify_ui::on_theme_changed(); }
    sync_glass_diffs(&old, &next); second::invalidate();
    if second::follow_settings() | clock_changed | start_icon_changed | moved | motion_changed || old != next { relook(true); }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_idle_bar_acknowledges_after_the_window_is_destroyed() {
        unsafe {
            // A private message-only window: no visible UI and no messages to a running bar.
            let hwnd = CreateWindowExW(0, wide("STATIC").as_ptr(), null(), 0, 0, 0, 0, 0, HWND_MESSAGE, null_mut(), null_mut(), null());
            assert!(!hwnd.is_null());
            assert_eq!(finish(hwnd, idle::Activity { recording: true, ..Default::default() }), 0);
            assert_ne!(IsWindow(hwnd), 0);
            assert_eq!(finish(hwnd, idle::Activity::default()), 0x5752);
            assert_eq!(IsWindow(hwnd), 0);
            assert_eq!(finish(null_mut(), idle::Activity::default()), 0);
        }
    }
}
