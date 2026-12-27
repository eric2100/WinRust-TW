//! Localized access keys for built-in commands and WM_MENUCHAR handling for themed menus.
use super::*;

// Open, cut, copy, copy path, rename, delete, properties | paste, new, select all.
// Keep the two groups independent: the user only sees one popup at a time.
pub(crate) fn access_keys(lang: winrust_common::Lang) -> [u8; 10] {
    use winrust_common::Lang::*;
    *match lang {
        ZhTw | Zh | Ja | Ko => b"OTCAMDRPWA",
        De => b"OAKPULREVW",
        Es => b"ATCPNESVWL",
        Fr => b"OUCARSPLNT",
        Pt => b"ARCPNEDVWT",
        Tr => b"AEKYSDOZNT",
        Cs => b"OVKCPDSWNA",
        En | Ru | Uk => b"OXCAMDRVWA",
    }
}

// Only built-in commands opt in. Never parse a path or an extension's name as a key.
pub(crate) unsafe fn access_item(m: HMENU, id: usize, glyph: &'static str, label: &str, key: u8, hint: &str, sub: HMENU) {
    let mut caption = format!("{label} ({})", char::from(key));
    if !hint.is_empty() {
        caption.push('\t');
        caption.push_str(hint);
    }
    insert(m, id, &caption, glyph, false, false, sub);
    ITEMS.with_borrow_mut(|v| if let Some(e) = v.last_mut() { e.access = Some(key); });
}

pub(crate) unsafe fn file_item(m: HMENU, id: u32, glyph: &'static str, label: &str) {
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

fn accelerator(label: &[u16]) -> Option<u16> {
    let mut chars = label.iter().copied();
    while let Some(c) = chars.next() {
        if c == b'&' as u16 {
            let key = chars.next()?;
            if key != b'&' as u16 { return Some(key); }
        }
    }
    None
}

/// Native menus otherwise leave WM_MENUCHAR to the owner for themed rows with an & accelerator.
pub unsafe fn menu_char(m: HMENU, pressed: u16) -> Option<LRESULT> {
    let key = char::from_u32(pressed as u32)?.to_lowercase().next()?;
    let mut hi = None;
    let mut hits = Vec::new();
    for pos in 0..GetMenuItemCount(m).max(0) as u32 {
        let mut mi = MENUITEMINFOW { cbSize: size_of::<MENUITEMINFOW>() as u32, fMask: MIIM_DATA | MIIM_STATE, ..Default::default() };
        if GetMenuItemInfoW(m, pos, 1, &mut mi) == 0 { continue; }
        if mi.fState & MFS_HILITE != 0 { hi = Some(pos); }
        if mi.fState & MFS_DISABLED != 0 { continue; }
        let Some(e) = ours(ODT_MENU, mi.dwItemData) else { continue };
        let mnemonic = if e.shell { accelerator(parts(e).0) } else { e.access.map(u16::from) };
        if mnemonic.and_then(|c| char::from_u32(c as u32)).and_then(|c| c.to_lowercase().next()) == Some(key) {
            hits.push(pos);
        }
    }
    match hits.as_slice() {
        [] => None,
        [pos] => Some((pos | MNC_EXECUTE << 16) as LRESULT),
        _ => { let p = hits.iter().find(|&&p| hi.is_none_or(|hi| p > hi)).unwrap_or(&hits[0]); Some((p | MNC_SELECT << 16) as LRESULT) }
    }
}
