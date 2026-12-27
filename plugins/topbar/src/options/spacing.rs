use super::{Opt, opt, sc};

/// The air on each side of an app icon, in logical px, by the Spacing option: normal, tight, tighter, wide, very wide.
/// The settings list shows them narrowest first.
pub(crate) const SPACING_AIR: [i32; 5] = [8, 4, 6, 11, 14];

fn spacing_air() -> i32 {
    SPACING_AIR.get(opt(Opt::Spacing) as usize).copied().unwrap_or(SPACING_AIR[0])
}

/// How much wider (or narrower) than normal an icon-only app button is, in logical px: both sides' air.
pub(crate) fn spacing_delta() -> i32 {
    2 * (spacing_air() - SPACING_AIR[0])
}

/// The air on each side of an app icon, scaled: what `fit::compact_width` adds to the icon.
pub(crate) fn icon_air() -> i32 {
    sc(spacing_air())
}
