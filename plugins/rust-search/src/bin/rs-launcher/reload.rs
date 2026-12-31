//! Cooperate only with a no-argument request. Never accept a path, run code or relax UIPI.
//! Registration happens after startup so a nested dialog cannot exit a half-built launcher.
use crate::*;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

thread_local! { static MESSAGE: std::cell::Cell<u32> = const { std::cell::Cell::new(0) }; }
static JOBS: AtomicUsize = AtomicUsize::new(0);

pub(super) fn register() {
    MESSAGE.set(unsafe { RegisterWindowMessageW(windows_sys::w!("WinRust.TW.ReloadIfIdle.v1")) });
}

pub(super) fn requested(m: u32) -> bool {
    m != 0 && m == MESSAGE.get()
}

// Register before spawning: a check between thread creation and its first instruction
// must not interrupt a file operation. A download keeps the guard through delivery.
pub(crate) struct Job(());
impl Job {
    pub(crate) fn begin() -> Self {
        JOBS.fetch_add(1, SeqCst);
        Self(())
    }
}
impl Drop for Job {
    fn drop(&mut self) { JOBS.fetch_sub(1, SeqCst); }
}

pub(crate) fn worker<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) {
    let job = Job::begin();
    std::thread::spawn(move || {
        let _job = job;
        f()
    });
}

unsafe extern "system" fn no_visible_window(w: HWND, _: LPARAM) -> i32 {
    let mut pid = 0;
    GetWindowThreadProcessId(w, &mut pid);
    i32::from(pid != std::process::id() || IsWindowVisible(w) == 0)
}

pub(super) unsafe fn request(h: HWND, wp: WPARAM, lp: LPARAM) -> LRESULT {
    // Includes app/mod store, issue form and modal dialogs on any thread. Enumeration
    // failure also defers the restart. DestroyWindow runs the normal WM_DESTROY path.
    if wp != 0 || lp != 0 || IsWindowVisible(h) != 0 || EnumWindows(Some(no_visible_window), 0) == 0
        || JOBS.load(SeqCst) != 0 || !state::idle_for_reload() || DestroyWindow(h) == 0 { return 0; }
    0x5752
}

#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn relaunch_must_not_replay_logon_commands() {
        st(|s| s.mods = winrust_common::mods::parse("command Example = unused\nstartup Only once = unused"));
        assert!(!state::idle_for_reload());
        st(|s| s.mods = winrust_common::mods::parse("command Example = unused"));
        assert!(state::idle_for_reload());
        st(|s| *s = St::default());
    }

    #[test]
    fn pending_activity_blocks_even_while_hidden() {
        for edit in [
            (|s: &mut St| s.alpha = 1.0) as fn(&mut St),
            |s| s.ta = 1.0,
            |s| s.checking_drives = true,
            |s| s.recheck_drives = true,
            |s| s.purge = Some(Purge::Working(String::new())),
            |s| s.purge = Some(Purge::Scanning(String::new())),
            |s| s.rename = Some(String::new()),
            |s| s.pending_input = Some(65),
            |s| s.stale = true,
            |s| s.enter = Some((crate::keys::Enter::Reveal, Instant::now())),
            |s| s.edit.drag = true,
        ] {
            st(edit);
            assert!(!state::idle_for_reload());
            st(|s| *s = St::default());
        }
        st(|_| assert!(!state::idle_for_reload()));
        assert!(state::idle_for_reload());
    }

    #[test]
    fn idle_request_only_acknowledges_a_successfully_destroyed_hidden_card() {
        unsafe {
            let m = RegisterWindowMessageW(windows_sys::w!("WinRust.TW.ReloadIfIdle.v1"));
            assert_ne!(m, 0);
            // Direct dispatch on a disposable hidden STATIC gets the real window cleanup
            // without running launcher startup, taking hotkeys, or targeting the user's search.
            let h = CreateWindowExW(WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW, windows_sys::w!("STATIC"), null(),
                WS_POPUP, 0, 0, 1, 1, null_mut(), null_mut(), GetModuleHandleW(null()), null());
            assert!(!h.is_null());
            assert!(!super::requested(0));
            assert!(!super::requested(m));
            super::register();
            assert!(super::requested(m));
            assert_eq!(wndproc(h, m, 1, 0), 0);
            assert_eq!(wndproc(h, m, 0, 1), 0);
            let job = super::Job::begin();
            assert_eq!(wndproc(h, m, 0, 0), 0);
            drop(job);
            st(|s| s.busy = true);
            assert_eq!(wndproc(h, m, 0, 0), 0);
            assert_ne!(IsWindow(h), 0);
            st(|s| s.busy = false);
            assert_eq!(wndproc(h, m, 0, 0), 0x5752);
            assert_eq!(IsWindow(h), 0);
            assert_eq!(super::request(null_mut(), 0, 0), 0);
        }
    }
}
