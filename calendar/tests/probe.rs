#[test]
fn packaged_calendar() {
    let exe = env!("CARGO_BIN_EXE_almanac");
    for (version, code) in [(env!("CARGO_PKG_VERSION"), 0), ("invalid", 11)] {
        let result = std::process::Command::new(exe)
            .args(["--calendar-probe", version]).status().unwrap();
        assert_eq!(result.code(), Some(code));
    }
}
