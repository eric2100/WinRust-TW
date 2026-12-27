#[cfg(test)]
#[test]
fn start_recent_layout_preserves_the_legacy_flag() {
    use StartRecentLayout::*;
    assert_eq!(StartRecentLayout::from_opt(0), Off);
    assert_eq!(StartRecentLayout::from_opt(1), Vertical);
    assert_eq!(StartRecentLayout::from_opt(2), Horizontal);
    assert_eq!(StartRecentLayout::from_opt(3), Off);
    assert_eq!([Off as u32, Vertical as u32, Horizontal as u32], [0, 1, 2]);
}
