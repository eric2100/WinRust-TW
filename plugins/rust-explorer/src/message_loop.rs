//! Process browser and desktop shortcuts before dispatching messages to the focused window.
use super::*;

/// The browser handle is null when this thread owns the desktop.
pub(super) unsafe fn run(browser: HWND) {
    unsafe {
        let mut msg = std::mem::zeroed();
        while runtime_guard::next_message(&mut msg) {
            let list = ST.with_borrow(|st| st.list);
            // Before translating or dispatching to the focused child: the list, address/search
            // edit and navigation all share the close-tab and reopen-tab shortcuts, but owned dialogs have their own root
            // and bare/Shift-only bindings must not steal typing in text boxes.
            if (msg.message == WM_KEYDOWN || msg.message == WM_SYSKEYDOWN)
                && !browser.is_null() && GetAncestor(msg.hwnd, GA_ROOT) == browser && IsWindowEnabled(browser) != 0
            {
                let mods = winrust_common::shortcuts::current_mods();
                if handlers::allow_close_tab_globally(msg.hwnd == list, mods)
                    && winrust_common::shortcuts::get(winrust_common::shortcuts::Action::ExplorerCloseTab).matches(mods, msg.wParam as u32)
                {
                    if msg.lParam & (1 << 30) == 0 { tab_close(browser); }
                    continue;
                }
                if handlers::allow_close_tab_globally(msg.hwnd == list, mods)
                    && winrust_common::shortcuts::get(winrust_common::shortcuts::Action::ExplorerReopenTab).matches(mods, msg.wParam as u32)
                {
                    if msg.lParam & (1 << 30) == 0 { tab_reopen(browser); }
                    continue;
                }
            }
            // F11 (configurable): the whole screen and back, as in Explorer (#779)
            if (msg.message == WM_KEYDOWN || msg.message == WM_SYSKEYDOWN)
                && !browser.is_null() && GetAncestor(msg.hwnd, GA_ROOT) == browser
            {
                let mods = winrust_common::shortcuts::current_mods();
                let vk = msg.wParam as u32;
                if winrust_common::shortcuts::get(winrust_common::shortcuts::Action::ExplorerFullscreen).matches(mods, vk)
                    && handlers::allow_fullscreen_key(focus_is_text_input(browser), mods, vk)
                {
                    if msg.lParam & (1 << 30) == 0 {
                        toggle_fullscreen(browser);
                    }
                    continue;
                }
            }
            // ` opens Terminal in the folder shown; WM_CHAR already accounts for Shift and the layout, edit boxes are left alone
            if msg.message == WM_CHAR && msg.wParam == b'`' as usize && !msg.hwnd.is_null() {
                let list = ST.with_borrow(|st| st.list);
                let root = GetAncestor(list, GA_ROOT);
                let dir = cur_dir();
                if (msg.hwnd == list || desk() && msg.hwnd == root) && dir.is_absolute() && !this_pc(&dir) && !sh::is_portable(&dir) {
                    if msg.lParam & (1 << 30) == 0 { open_term(root, &dir); } // once per press
                    continue;
                }
            }
            if matches!(msg.message, WM_MOUSEWHEEL | WM_MOUSEHWHEEL) && folder_wheel(&msg) { continue; }
            if msg.message == WM_KEYDOWN || msg.message == WM_SYSKEYDOWN {
                let mods = winrust_common::shortcuts::current_mods();
                let is_undo = winrust_common::shortcuts::get(winrust_common::shortcuts::Action::ExplorerUndo).matches(mods, msg.wParam as u32);
                let is_redo = winrust_common::shortcuts::get(winrust_common::shortcuts::Action::ExplorerRedo).matches(mods, msg.wParam as u32);
                if is_undo || is_redo {
                    let root = GetAncestor(msg.hwnd, GA_ROOT);
                    let target = if !browser.is_null() { browser } else if desk() { FindWindowW(w("Progman").as_ptr(), w("rs-desktop").as_ptr()) } else { ptr::null_mut() };
                    if !target.is_null() && root == target && IsWindowEnabled(target) != 0 && !focus_is_text_input(target) {
                        if msg.lParam & (1 << 30) == 0 {
                            if is_undo { undo_last(target); } else { redo_last(target); }
                        } // first key-down only; edit boxes keep native text undo/redo
                        continue;
                    }
                }
            }
            if wndproc::dispatch_loop_key(&msg, list) { continue; }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
