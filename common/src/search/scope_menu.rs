use super::scope::settings;
use std::{fs, ptr::null_mut};
use windows_sys::Win32::{Foundation::*, UI::WindowsAndMessaging::*};
pub fn title() -> &'static str {
    crate::t!("Область поиска","Search scope",tw:"搜尋範圍",zh:"搜索范围",ja:"検索範囲",ko:"검색 범위",de:"Suchbereich",fr:"Zone de recherche",pt:"Escopo da pesquisa",es:"Ámbito de búsqueda",cs:"Rozsah hledání",uk:"Область пошуку",tr:"Arama kapsamı",ar:"نطاق البحث")
}
/// # Safety
/// Owner must be a valid window on this thread.
pub unsafe fn show(owner: HWND) {
    unsafe {
        let mut drives = settings();
        let m = CreatePopupMenu();
        if m.is_null() {
            return;
        }
        let item = |id: usize, title: &str, on: bool| {
            let s: Vec<_> = title.encode_utf16().chain([0]).collect();
            AppendMenuW(m, if on { MF_CHECKED } else { MF_STRING }, id, s.as_ptr());
        };
        let all = super::drive_letters();
        if drives == "*" {
            drives = all.iter().collect();
        }
        item(
            3,
            crate::t!("Все диски","All drives",tw:"所有磁碟機",zh:"所有驱动器",ja:"全ドライブ",ko:"모든 드라이브",fr:"Tous les lecteurs",es:"Todas las unidades",de:"Alle Laufwerke",pt:"Todas as unidades",cs:"Všechny jednotky",uk:"Усі диски",tr:"Tüm sürücüler",ar:"كل الأقراص"),
            all.iter().all(|d| drives.contains(*d)),
        );
        for d in all {
            item(d as usize, &format!("{d}:\\"), drives.contains(d))
        }
        let mut r = RECT::default();
        GetWindowRect(owner, &mut r);
        let id = TrackPopupMenu(m, TPM_RETURNCMD | TPM_NONOTIFY, r.left + 48, r.top + 50, 0, owner, null_mut());
        DestroyMenu(m);
        let Some(path) = super::exclude_file().map(|p| p.with_file_name("search-scope.txt")) else {
            return;
        };

        match id {
            3 => drives = "*".into(),
            65..=90 => {
                let d = id as u8 as char;
                if drives.contains(d) {
                    drives.retain(|c| c != d)
                } else {
                    drives.push(d)
                }
            }
            _ => return,
        }
        if drives.is_empty() {
            return;
        }
        if let Some(dir) = path.parent() {
            let _ = fs::create_dir_all(dir);
        }
        if crate::style::write_atomic_bytes(&path, format!("native\n{drives}\n").as_bytes()).is_err() {
            MessageBoxW(
                owner,
                windows_sys::w!("search-scope.txt"),
                windows_sys::w!("WinRust"),
                MB_ICONERROR,
            );
        }
    }
}

use crate::shortcuts::{self, Action};
pub fn trigger(action: Action, wp: usize, lp: isize) -> bool {
    let mods = shortcuts::current_mods();
    lp & (1 << 30) == 0
        && ((0x70..=0x87).contains(&wp) || mods & 0xb != 0)
        && shortcuts::get(action).matches(mods, wp as u32)
}
pub fn key(action: Action) -> String {
    shortcuts::get(action).display()
}
