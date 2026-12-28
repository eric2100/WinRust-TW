//! Read-only integration checks. Run with the TW two-line clock set to 24h, seconds and lunar date.
//! Only window geometry comes from the running shell. All layout and font calls use this build.
use super::*;

#[test]
#[ignore = "needs an unlocked local dual-monitor desktop with two horizontal TW bars"]
fn dual_console_clock() {
    unsafe {
        assert_eq!(GetSystemMetrics(SM_REMOTESESSION), 0, "RDP session");
        assert_eq!(GetSystemMetrics(SM_CMONITORS), 2, "expected two live displays");
        let first = check_clock("topbar", false);
        let second = check_clock("topbar_second", true);
        assert_ne!(first, second, "both bars are on the same monitor");
    }
}

#[test]
#[ignore = "needs a live RDP session with a horizontal TW bar"]
fn rdp_clock() {
    unsafe {
        assert_ne!(GetSystemMetrics(SM_REMOTESESSION), 0, "not in RDP");
        check_clock("topbar", false);
    }
}

unsafe fn check_clock(class: &str, secondary: bool) -> HMONITOR {
    let hwnd = FindWindowW(wide(class).as_ptr(), null());
    assert!(!hwnd.is_null() && IsWindowVisible(hwnd) != 0 && IsHungAppWindow(hwnd) == 0);
    at_monitor(hwnd, || {
        let mon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONULL);
        let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..zeroed() };
        let mut rect: RECT = zeroed();
        assert!(!mon.is_null() && GetMonitorInfoW(mon, &mut info) != 0 && GetWindowRect(hwnd, &mut rect) != 0);
        let m = info.rcMonitor;
        let (mut dx, mut dy) = (0, 0);
        assert_eq!(GetDpiForMonitor(mon, MDT_EFFECTIVE_DPI, &mut dx, &mut dy), 0);
        assert_eq!((dx, dy), (GetDpiForWindow(hwnd), GetDpiForWindow(hwnd)));
        assert!(dx > 0 && rect.left >= m.left && rect.right <= m.right && rect.right > rect.left);
        let h = rect.bottom - rect.top;
        assert_eq!(h, sc(48), "this check expects the standard horizontal 48px bar");
        assert!(rect.top >= m.top && rect.bottom <= m.bottom);
        assert!(rect.bottom <= info.rcWork.top || rect.top >= info.rcWork.bottom, "desktop overlaps bar");

        let before = display_now();
        let (first, second) = clock_texts();
        let after = display_now();
        let (date, time) = first.rsplit_once(' ').expect("date and time");
        assert!([before, after].iter().any(|t| {
            date.starts_with(&format!("{:04}/{:02}/{:02}", t.wYear, t.wMonth, t.wDay))
                && time == format!("{:02}:{:02}:{:02}", t.wHour, t.wMinute, t.wSecond)
        }), "date or 24h clock with seconds missing");
        assert!(second.contains('年') && second.contains('月'), "no lunar date");
        assert!(!first.contains('…') && !second.contains('…'));

        // Match calendar_clock's separate regular, semibold and seconds runs. Do not log reminder text.
        let [regular, small, _, bold] = bar_fonts();
        let dc = CreateCompatibleDC(null_mut());
        assert!(!dc.is_null());
        let (date_w, date_h) = text_size(dc, regular, date);
        let (major_w, major_h) = text_size(dc, bold, &time[..5]);
        let (secs_w, secs_h) = text_size(dc, regular, &time[5..]);
        let (lunar, tail) = second.split_once('·').unwrap_or((&second, ""));
        let (lunar_w, lunar_h) = text_size(dc, small, lunar);
        let (event_w, event_h) = if tail.is_empty() { (0, 0) } else { text_size(dc, small, &format!("·{tail}")) };
        DeleteDC(dc);
        let first_w = date_w + sc(6) + major_w + secs_w;
        let second_w = lunar_w + event_w;
        let max_h = date_h.max(major_h).max(secs_h).max(lunar_h).max(event_h);
        let cell = if secondary { layout::clock_w() - sc(6) } else { clock_width_for(false) };
        let row = (h - 2 * bar_btn_inset()) / 2;
        println!("{class} {}x{} at {},{} dpi={dx} bar={h} clock={first_w}/{second_w}px available={cell}px line={max_h}/{row}px time={time} lunar=yes",
            m.right - m.left, m.bottom - m.top, m.left, m.top);
        assert!(date_w > 0 && major_w > 0 && secs_w > 0 && lunar_w > 0 && max_h > 0);
        assert!(cell <= rect.right - rect.left && first_w <= cell && second_w <= cell && max_h <= row);
        mon
    })
}
