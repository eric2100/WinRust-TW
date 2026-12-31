/// Strips a Windows shortcut extension (`.lnk` / `.url` / `.pif`) when a non-empty stem precedes it.
fn strip_link_ext(name: &str) -> &str {
    let Some(i) = name.len().checked_sub(4).filter(|&i| i > 0 && name.is_char_boundary(i)) else { return name };
    let (stem, ext) = name.split_at(i);
    if !stem.ends_with(['\\', '/']) && [".lnk", ".url", ".pif"].iter().any(|x| ext.eq_ignore_ascii_case(x)) { stem } else { name }
}

/// Display text of a row: shortcuts always hide their `.lnk` / `.url` / `.pif` extension (matching Explorer),
/// and desktop rows also reduce public-desktop paths to the file name and localize the Recycle Bin.
pub(super) fn shown_name(name: &str, desktop: bool, is_dir: bool) -> String {
    let full_paths = ui::searching() || ST.with(|c| c.try_borrow().is_ok_and(|st| is_home(&st.dir)));
    display_label(name, desktop, full_paths, is_dir)
}
