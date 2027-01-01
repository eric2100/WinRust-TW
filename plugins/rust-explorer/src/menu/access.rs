// Open, cut, copy, copy path, rename, delete, properties | paste, new, select all.
// Keep the two groups independent: the user only sees one popup at a time.
pub(super) fn access_keys(lang: winrust_common::Lang) -> [u8; 10] {
    use winrust_common::Lang::*;
    *match lang {
        ZhTw | Zh | Ja | Ko => b"OTCAMDRPWA",
        De => b"OAKPULREVW",
        Es => b"ATCPNESVWL",
        Fr => b"OUCARSPLNT",
        Pt => b"ARCPNEDVWT",
        Tr => b"AEKYSDOZNT",
        Cs => b"OVKCPDSWNA",
        En | Ru | Uk | Ar | Pl | Id | Nl | It | Lo => b"OXCAMDRVWA",
    }
}

// Only built-in commands opt in. Never parse a path or an extension's name as a key.
pub(super) unsafe fn access_item(m: HMENU, id: usize, glyph: &'static str, label: &str, key: u8, hint: &str, sub: HMENU) {
    let mut caption = format!("{label} ({})", char::from(key));
    if !hint.is_empty() {
        caption.push('\t');
        caption.push_str(hint);
    }
    insert(m, id, &caption, glyph, false, false, sub);
    ITEMS.with_borrow_mut(|v| if let Some(e) = v.last_mut() { e.access = Some(key); });
}


pub(super) unsafe fn file_item(m: HMENU, id: u32, glyph: &'static str, label: &str) {
    use winrust_common::shortcuts::{get, Action};
    let (index, hint) = match id {
        crate::MENU_OPEN => (0, "Enter".into()),
        crate::MENU_CUT => (1, "Ctrl+X".into()),
        crate::MENU_COPY => (2, "Ctrl+C".into()),
        crate::MENU_COPY_PATH => (3, get(Action::ExplorerCopyPath).display()),
        crate::MENU_RENAME => (4, get(Action::ExplorerRename).display()),
        crate::MENU_DELETE => (5, get(Action::ExplorerDelete).display()),
        crate::MENU_PROPERTIES => (6, get(Action::ExplorerProperties).display()),
        _ => return item(m, id as usize, glyph, label, false),
    };
    access_item(m, id as usize, glyph, label, access_keys(winrust_common::lang())[index], &hint, ptr::null_mut());
}
