//! Only cooperative tray programs participate. No file manager, transfer,
//! document or editor windows are ever sent a close message.
use super::{i18n, session, plan::{accepted, may_request}};
use std::{path::Path, time::Duration, thread, ptr::null_mut};
use windows_sys::Win32::{
    Foundation::{CloseHandle, HWND},
    Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation},
    System::Threading::{OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION, WaitForSingleObject},
    UI::WindowsAndMessaging::*,
};

struct Find<'a> { id: u32, name: &'a str, window: HWND, busy: bool }

unsafe extern "system" fn visit(hwnd: HWND, data: isize) -> i32 {
    unsafe {
        let find = &mut *(data as *mut Find<'_>);
        let mut owner = 0;
        GetWindowThreadProcessId(hwnd, &mut owner);
        if owner != find.id { return 1; }
        let mut buf = [0u16; 128];
        let n = GetClassNameW(hwnd, buf.as_mut_ptr(), 128);
        let class = String::from_utf16_lossy(&buf[..n.max(0) as usize]);
        let yes = match find.name {
            "topbar.exe" => class == "topbar",
            "rs-launcher.exe" => class == "rs_launcher",
            "almanac.exe" if class == "#32770" => {
                let n = GetWindowTextW(hwnd, buf.as_mut_ptr(), 128);
                String::from_utf16_lossy(&buf[..n.max(0) as usize]).starts_with("西螺天云宮萬年曆")
            }
            _ => false,
        };
        if yes { find.window = hwnd; }
        if find.name != "topbar.exe" && IsWindowVisible(hwnd) != 0 { find.busy = true; }
        1
    }
}

fn window(name: &str, pid: u32, idle: bool) -> Option<HWND> {
    let mut f = Find { id: pid, name, window: null_mut(), busy: false };
    unsafe {
        if EnumWindows(Some(visit), (&mut f as *mut Find<'_>) as isize) == 0 || f.window.is_null()
            || IsHungAppWindow(f.window) != 0 || (idle && f.busy)
            || (name == "topbar.exe" && IsWindowVisible(f.window) == 0) { return None; }
    }
    Some(f.window)
}

fn elevated(pid: u32) -> Option<bool> {
    unsafe {
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if p.is_null() { return None; }
        let mut tok = null_mut();
        let ok = OpenProcessToken(p, TOKEN_QUERY, &mut tok);
        CloseHandle(p);
        if ok == 0 { return None; }
        let mut value = TOKEN_ELEVATION::default();
        let mut len = 0;
        let ok = GetTokenInformation(tok, TokenElevation, (&mut value as *mut TOKEN_ELEVATION).cast(),
            size_of::<TOKEN_ELEVATION>() as u32, &mut len);
        CloseHandle(tok);
        (ok != 0).then_some(value.TokenIsElevated != 0)
    }
}

pub(super) fn exit_if_idle(name: &str, dst: &Path, sid: u32, pid: u32, created: u64) -> bool {
    let active = !i18n::install::is_fullscreen_or_busy() && unsafe { !GetForegroundWindow().is_null() };
    // The calendar is launched directly; never change its privilege level.
    if name == "almanac.exe" && !matches!((elevated(pid), elevated(std::process::id())), (Some(a),Some(b)) if a == b) {
        return false;
    }
    let target = dst.to_string_lossy().to_lowercase();
    let same = i18n::install::running_exe_snapshot().iter().any(|(id, p, t)| {
        *id == pid && *t == Some(created) && i18n::install::matches_exe_or_old(p, &target)
    });
    if !may_request(active, sid, session(pid).unwrap_or(0), same) { return false; }
    let Some(h) = window(name, pid, true) else { return false };
    unsafe {
        let msg = RegisterWindowMessageW(crate::wide("WinRust.TW.ReloadIfIdle.v1").as_ptr());
        if msg == 0 { return false; }
        let handle = OpenProcess(0x0010_0000, 0, pid); // SYNCHRONIZE only
        if handle.is_null() { return false; }
        let mut owner = 0;
        GetWindowThreadProcessId(h, &mut owner);
        let mut result = 0;
        let sent = owner == pid && WaitForSingleObject(handle, 0) == 258
            && SendMessageTimeoutW(h, msg, 0, 0, SMTO_ABORTIFHUNG | SMTO_BLOCK, 10000, &mut result) != 0;
        // Older builds and busy components veto. Never terminate them.
        let exited = accepted(sent, result) && WaitForSingleObject(handle, 15000) == 0;
        CloseHandle(handle);
        exited
    }
}

fn current(name: &str, dst: &Path, sid: u32, old: u32) -> Option<u32> {
    i18n::proc::list().into_iter().find_map(|(id, leaf)| {
        (id != old && leaf.eq_ignore_ascii_case(name) && session(id) == Some(sid)
            && i18n::proc::exe_path(id).is_some_and(|p| p.eq_ignore_ascii_case(&dst.to_string_lossy()))).then_some(id)
    })
}

pub(super) fn launch(name: &str, dst: &Path, sid: u32, old: u32) -> bool {
    use std::os::windows::process::CommandExt;
    // The shell can bring the taskbar back itself. Give it a head start,
    // then use the installed tasks rather than inheriting SYSTEM privileges.
    let mut ready = None;
    let mut stable = 0;
    let mut requested = false;
    for attempt in 0..60 {
        thread::sleep(Duration::from_millis(250));
        let live = current(name, dst, sid, old);
        if live.is_none() && !requested && attempt >= 5 {
            requested = true;
            match name {
                "almanac.exe" => {
                    let _ = std::process::Command::new(dst).arg("--tray").creation_flags(0x0800_0000).spawn();
                }
                "rs-launcher.exe" => { let _ = crate::task::run("rs-launcher"); }
                "topbar.exe" => { let _ = crate::task::run("topbar"); }
                _ => return false,
            }
        }
        let ok = live.filter(|&id| window(name, id, false).is_some());
        if ok.is_some() && ready == ok {
            stable += 1;
            if stable >= 4 { return true; }
        } else { stable = 0; }
        ready = ok;
    }
    false
}
