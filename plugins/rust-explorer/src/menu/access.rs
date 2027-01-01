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
    if sub.is_null() {
        item_key(m, id, glyph, &caption, char::from(key));
    } else {
        insert(m, id, &caption, glyph, false, false, sub);
        ITEMS.with_borrow_mut(|v| if let Some(e) = v.last_mut() { e.access = Some(key); });
    }
}


pub(super) unsafe fn file_item(m: HMENU, id: u32, glyph: &'static str, label: &str) {
    file_item_for(m, id, glyph, label, winrust_common::lang());
}

unsafe fn file_item_for(m: HMENU, id: u32, glyph: &'static str, label: &str, language: winrust_common::Lang) {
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
    // The two Chinese Delete translations already include a Windows mnemonic.
    // Leave custom entries and every other translated label alone.
    let label = if id == crate::MENU_DELETE { label.strip_suffix("(D)").unwrap_or(label).trim_end() } else { label };
    access_item(m, id as usize, glyph, label, access_keys(language)[index], &hint, ptr::null_mut());
}

#[test]
fn delete_caption_follows_the_menu_language() {
    use winrust_common::Lang::*;
    use winrust_common::shortcuts::{get, Action};
    let shortcut = get(Action::ExplorerDelete).display();
    for (language, text, expected, key) in [
        (ZhTw, "刪除(D)", "刪除 (D)", b'D'), (Zh, "删除(D)", "删除 (D)", b'D'),
        (En, "Delete", "Delete (D)", b'D'), (Ru, "Удалить", "Удалить (D)", b'D'),
        (De, "Löschen", "Löschen (L)", b'L'), (Es, "Eliminar", "Eliminar (E)", b'E'),
        (Fr, "Supprimer", "Supprimer (S)", b'S'),
    ] {
        unsafe {
            let m = CreatePopupMenu();
            let _guard = Popup::new(m);
            file_item_for(m, crate::MENU_DELETE, "", text, language);
            ITEMS.with_borrow(|v| {
                let (caption, hint) = parts(v.last().unwrap());
                assert_eq!(String::from_utf16_lossy(caption), expected);
                assert_eq!(String::from_utf16_lossy(hint), shortcut);
            });
            assert_eq!(menu_char(m, key as u16), Some((MNC_EXECUTE << 16) as LRESULT));
            if key != b'D' { assert_eq!(menu_char(m, b'D' as u16), None); }
        }
    }
}
