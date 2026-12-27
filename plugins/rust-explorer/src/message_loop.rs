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
            if msg.message == WM_MOUSEWHEEL && folder_wheel(&msg) { continue; }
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
            if desk() && desk::context_key(&msg) { continue; }
            // Shift+F10 arrives as WM_SYSKEYDOWN, which the list never reports as LVN_KEYDOWN: open the same menu as VK_APPS.
            // Only the list or the window itself: while an edit has focus its own menu must stay untouched (#670).
            if !desk() && (msg.message == WM_KEYDOWN || msg.message == WM_SYSKEYDOWN) && msg.wParam == 0x79 /* VK_F10 */
                && msg.lParam & (1 << 30) == 0
            {
                let mods = winrust_common::shortcuts::current_mods();
                let shift_f10_free = !winrust_common::shortcuts::ALL.iter().any(|&a| {
                    a.tool() == winrust_common::shortcuts::Tool::Explorer
                        && winrust_common::shortcuts::get(a).matches(winrust_common::shortcuts::MOD_SHIFT, 0x79)
                });
                let root = GetAncestor(msg.hwnd, GA_ROOT);
                if mods == winrust_common::shortcuts::MOD_SHIFT && shift_f10_free && (msg.hwnd == list || msg.hwnd == root) {
                    keyboard_menu(root, list);
                    continue;
                }
            }
            if (msg.message == WM_KEYDOWN || msg.message == WM_SYSKEYDOWN) && msg.hwnd == list {
                let mods = winrust_common::shortcuts::current_mods();
                if handlers::handle_list_key(GetAncestor(msg.hwnd, GA_ROOT), msg.wParam as u32, mods) {
                    continue;
                }
                if msg.message == WM_SYSKEYDOWN && !desk() && msg.wParam == 0x26 {
                    use winrust_common::shortcuts::{ALL, get, Action, Tool, MOD_ALT};
                    let alt_up_free = !ALL.iter().any(|&a| a.tool() == Tool::Explorer && get(a).matches(MOD_ALT, 0x26));
                    if !get(Action::ExplorerParent).is_none() && mods == MOD_ALT && alt_up_free {
                        PostMessageW(GetAncestor(msg.hwnd, GA_ROOT), WM_NAV, 4, 0);
                        continue;
                    }
                }
            } else if msg.message == WM_SYSKEYDOWN && !desk() {
                // Alt+Left / Right / Up / Enter / D arrive as WM_SYSKEYDOWN at the list, which never reports them: handle them here
                use winrust_common::shortcuts::{ALL, current_mods, get, Action, Tool, MOD_ALT};
                let (vk, mods) = (msg.wParam as u32, current_mods());
                let alt_d_free = !ALL.iter().any(|&a| a.tool() == Tool::Explorer && get(a).matches(MOD_ALT, 0x44));
                let alt_up_free = !ALL.iter().any(|&a| a.tool() == Tool::Explorer && get(a).matches(MOD_ALT, 0x26));
                let act = if get(Action::ExplorerBack).matches(mods, vk) {
                    1
                } else if get(Action::ExplorerForward).matches(mods, vk) {
                    2
                } else if get(Action::ExplorerProperties).matches(mods, vk) {
                    3
                } else if vk == 0x26 && mods == MOD_ALT && !get(Action::ExplorerParent).is_none() && alt_up_free {
                    4
                } else if vk == 0x44 && mods == MOD_ALT && alt_d_free {
                    5
                } else {
                    0
                };
                if act != 0 { PostMessageW(GetAncestor(msg.hwnd, GA_ROOT), WM_NAV, act, 0); continue; }
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
