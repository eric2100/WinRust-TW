#[test]
fn packaged_calendar() {
    let exe = env!("CARGO_BIN_EXE_almanac");
    for (version, code) in [(env!("CARGO_PKG_VERSION"), 0), ("invalid", 11)] {
        let result = std::process::Command::new(exe)
            .args(["--calendar-probe", version]).status().unwrap();
        assert_eq!(result.code(), Some(code));
    }
}

#[test]
fn calendar_version_matches_signing_contract() {
    let release = env!("CARGO_PKG_VERSION");
    let res = include_str!("../calendar.rc");
    for (name, version) in [("FileVersion", release.replace('-', ".")), ("ProductVersion", release.to_owned())] {
        assert!(res.contains(&format!(r#"VALUE "{name}","{version}""#)), "{name} must be {version}");
    }
}
