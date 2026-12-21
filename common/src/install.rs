//! Shared WinRust installation paths and metadata (`%ProgramFiles%\WinRust`, `version.txt`, and HKLM Uninstall metadata).
use std::{
    fs,
    path::{Path, PathBuf},
};

/// The "Installed apps" entry in HKLM: WinRust can be removed from Windows Settings even when the downloaded exe is gone (#178).
pub const ARP_KEY: &str = r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\WinRust";

/// `%ProgramFiles%\WinRust`, where the installed `WinRust.exe` and its update markers live.
pub fn home() -> PathBuf {
    PathBuf::from(std::env::var("ProgramFiles").unwrap_or_else(|_| r"C:\Program Files".into())).join("WinRust")
}

/// `%ProgramFiles%\WinRust\WinRust.exe`.
pub fn self_exe() -> PathBuf {
    home().join("WinRust.exe")
}

/// `%ProgramFiles%\WinRust\version.txt`.
pub fn version_file() -> PathBuf {
    home().join("version.txt")
}

fn installed_version_in(home_dir: &Path, arp_display_version: Option<&str>) -> Option<String> {
    if let Ok(v) = fs::read_to_string(home_dir.join("version.txt")) {
        let v = v.trim();
        if !v.is_empty() {
            return Some(v.to_string());
        }
    }
    let v = arp_display_version?.trim();
    if v.is_empty() {
        return None;
    }
    Some(if v.starts_with('v') { v.to_string() } else { format!("v{v}") })
}

/// The installed WinRust version: `version.txt` first, falling back to the HKLM Uninstall `DisplayVersion` value.
pub fn installed_version() -> Option<String> {
    let arp = crate::reg::get_text(ARP_KEY, "DisplayVersion");
    installed_version_in(&home(), arp.as_deref())
}

/// An official installation's AutoUpdate=1 is not consent to replace a custom build.
pub const TW_OPT_IN: &str = "ZhTwAutoUpdate";
pub fn autoupdate_enabled() -> bool {
    updates_allowed(crate::reg::get_dword(ARP_KEY, "AutoUpdate"), crate::reg::get_dword(ARP_KEY, TW_OPT_IN))
}

fn updates_allowed(value: Option<u32>, opt_in: Option<u32>) -> bool {
    value == Some(1) && opt_in == Some(1)
}

/// Only a fresh installation uses the new defaults. Older builds stored "follow Windows"
/// and the original icon sizes by leaving the corresponding preference files absent.
pub const TW_DEFAULTS: &str = "zh-tw-defaults";

fn tw_defaults_in(dir: &Path) -> bool {
    dir.join(TW_DEFAULTS).is_file() || !dir.join("WinRust.exe").is_file()
}

pub fn tw_defaults() -> bool {
    static FRESH: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *FRESH.get_or_init(|| tw_defaults_in(&home()))
}

/// `Some(enabled)` when `WinRust.exe` is installed under `%ProgramFiles%\WinRust`, or `None` when not installed.
pub fn autoupdate_state() -> Option<bool> {
    self_exe().is_file().then(autoupdate_enabled)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn package_update_preferences() {
        for value in [None, Some(0), Some(1), Some(2)] {
            for opt_in in [None, Some(0), Some(1), Some(2)] {
                assert_eq!(updates_allowed(value, opt_in), value == Some(1) && opt_in == Some(1), "{value:?}, {opt_in:?}");
            }
        }
    }

    #[test]
    fn package_fresh_and_legacy_profiles() {
        let dir = std::env::temp_dir().join(format!("winrust-profile-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        assert!(tw_defaults_in(&dir));
        fs::write(dir.join("WinRust.exe"), []).unwrap();
        assert!(!tw_defaults_in(&dir));
        fs::write(dir.join("zh-tw-defaults"), []).unwrap();
        assert!(tw_defaults_in(&dir));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn installed_version_prefers_marker_and_prefixes_arp_fallback() {
        let dir = std::env::temp_dir().join(format!("winrust-install-meta-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();

        assert_eq!(installed_version_in(&dir, None), None);
        assert_eq!(installed_version_in(&dir, Some("  ")), None);
        assert_eq!(installed_version_in(&dir, Some("0.8.7")).as_deref(), Some("v0.8.7"));
        assert_eq!(installed_version_in(&dir, Some("v0.8.7")).as_deref(), Some("v0.8.7"));

        fs::write(dir.join("version.txt"), " v0.8.8\r\n").unwrap();
        assert_eq!(installed_version_in(&dir, Some("0.8.7")).as_deref(), Some("v0.8.8"));

        fs::write(dir.join("version.txt"), "   \n").unwrap();
        assert_eq!(installed_version_in(&dir, Some("0.8.7")).as_deref(), Some("v0.8.7"));

        let _ = fs::remove_dir_all(&dir);
    }
}
