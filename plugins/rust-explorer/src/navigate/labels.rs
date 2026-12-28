/// Strips a Windows shortcut extension (`.lnk` / `.url` / `.pif`) when a non-empty stem precedes it.
fn strip_link_ext(name: &str) -> &str {
    let Some(i) = name.len().checked_sub(4).filter(|&i| i > 0 && name.is_char_boundary(i)) else { return name };
    let (stem, ext) = name.split_at(i);
    if !stem.ends_with(['\\', '/']) && [".lnk", ".url", ".pif"].iter().any(|x| ext.eq_ignore_ascii_case(x)) { stem } else { name }
}

/// Display text of a row: shortcuts always hide their `.lnk` / `.url` / `.pif` extension (matching Explorer),
/// and desktop rows also reduce public-desktop paths to the file name and localize the Recycle Bin.
pub(super) fn shown_name(name: &str, desktop: bool) -> String {
    let full_paths = ui::searching() || ST.with(|c| c.try_borrow().is_ok_and(|st| is_home(&st.dir)));
    display_label(name, desktop, full_paths)
}

/// The text of a row: the file name alone on the desktop, Home, and for search results (their rows carry whole paths),
/// the row's own name otherwise.
pub(crate) fn display_label(name: &str, desktop: bool, search: bool) -> String {
    if desktop && name == BIN { return t!("Корзина", "Recycle Bin", ar: "سلة المحذوفات", ja: "ごみ箱", pt: "Lixeira", zh: "回收站", es: "Papelera de reciclaje", de: "Papierkorb", fr: "Corbeille", tr: "Geri Dönüşüm Kutusu", tw: "資源回收筒", ko: "휴지통", uk: "Кошик", pl: "Kosz").to_string(); }
    if desktop { if let Some(n) = crate::display_name(name) { return n; } } // the other namespace rows (desk_sys.rs)
    // the file name of a `&str` path is a part of it, so `to_str` cannot fail: one copy, made after the extension is cut
    let shown = if desktop || search { std::path::Path::new(name).file_name().and_then(|n| n.to_str()).unwrap_or(name) } else { name.strip_prefix(r"\\").unwrap_or(name) }; // a computer of the Network page
    if desktop { strip_link_ext(shown) } else { shown }.to_string()
}
