/// Strips a Windows shortcut extension (`.lnk` / `.url` / `.pif`) when a non-empty stem precedes it.
fn strip_link_ext(name: &str) -> &str {
    let Some(i) = name.len().checked_sub(4).filter(|&i| i > 0 && name.is_char_boundary(i)) else { return name };
    let (stem, ext) = name.split_at(i);
    if !stem.ends_with(['\\', '/']) && [".lnk", ".url", ".pif"].iter().any(|x| ext.eq_ignore_ascii_case(x)) { stem } else { name }
}

/// Display text of a row: shortcuts always hide their `.lnk` / `.url` / `.pif` extension (matching Explorer),
/// and desktop rows also reduce public-desktop paths to the file name and localize the Recycle Bin.
pub(super) fn shown_name(name: &str, desktop: bool) -> String {
    display_label(name, desktop, ui::searching())
}

/// The text of a row: the file name alone on the desktop and for search results (their rows carry whole paths), the
/// row's own name otherwise.
fn display_label(name: &str, desktop: bool, search: bool) -> String {
    if desktop && let Some(n) = display_name(name) { return n; }
    if desktop && name == BIN { return t!("Корзина", "Recycle Bin", ja: "ごみ箱", pt: "Lixeira", zh: "回收站", es: "Papelera de reciclaje", de: "Papierkorb", fr: "Corbeille", tr: "Geri Dönüşüm Kutusu", tw: "資源回收筒", ko: "휴지통", uk: "Кошик").to_string(); }
    // the file name of a `&str` path is a part of it, so `to_str` cannot fail: one copy, made after the extension is cut
    let shown = if desktop || search { std::path::Path::new(name).file_name().and_then(|n| n.to_str()).unwrap_or(name) } else { name };
    if desktop { strip_link_ext(shown) } else { shown }.to_string()
}
