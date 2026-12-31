use super::*;

/// Only called after successfully placing our own executable. Never touches a running newer install.
pub(crate) fn record_installed(dir: &std::path::Path, own: &str) -> Result<(), String> {
    let version = dir.join("version.txt");
    let plugins = dir.join("plugins.txt");
    if fs::read_to_string(&version).unwrap_or_default().trim() != own {
        fs::write(version, own).map_err(|e| e.to_string())?;
    }
    if fs::read_to_string(&plugins).is_ok_and(|p| marker_outdated(own, p.trim())) {
        fs::write(plugins, own).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[test]
fn replacing_a_missing_executable_reconciles_newer_markers_only() {
    let dir = std::env::temp_dir().join(format!("tw-replace-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let version = dir.join("version.txt");
    let plugins = dir.join("plugins.txt");
    record_installed(&dir, "v0.9.1-1").unwrap();
    assert!(!plugins.exists());
    for (before, expected) in [("v0.9.1-10", "v0.9.1-2"), ("v0.9.1-1", "v0.9.1-1")] {
        fs::write(&version, before).unwrap();
        fs::write(&plugins, before).unwrap();
        record_installed(&dir, "v0.9.1-2").unwrap();
        assert_eq!(fs::read_to_string(&version).unwrap(), "v0.9.1-2");
        assert_eq!(fs::read_to_string(&plugins).unwrap(), expected);
    }
    fs::remove_file(version).unwrap();
    fs::remove_file(plugins).unwrap();
    fs::remove_dir(dir).unwrap();
}
