//! Repeatable restart/rollback tests. They never open or stop a live WinRust process.
#[path = "../src/install/staging.rs"]
#[allow(dead_code)]
mod staging;
#[path = "../src/update/swap.rs"]
#[allow(dead_code)]
mod swap;
#[path = "../src/update/reload/plan.rs"]
mod plan;
use plan::*;
use std::{fs, cell::RefCell};

#[test]
fn only_known_background_apps_are_eligible() {
    for name in ["topbar.exe", "rs-launcher.exe", "almanac.exe"] {
        assert!(eligible(true, name, 1));
        assert!(!eligible(false, name, 1));
        assert!(!eligible(true, name, 0));
        assert!(!eligible(true, name, 2));
    }
    for name in ["", "rs.exe", "rust-explorer.exe", "rs-shell.exe", "wintools.exe", "WinRust.exe", "../topbar.exe", "topbar.exe.old"] {
        assert!(!eligible(true, name, 1));
    }
}

#[test]
fn reload_is_after_the_entire_update_only() {
    assert!(can_activate(true, true, true, true));
    for flags in [(false,true,true,true),(true,false,true,true),(true,true,false,true),(true,true,true,false)] {
        assert!(!can_activate(flags.0, flags.1, flags.2, flags.3));
    }
}

#[test]
fn failed_start_restores_exact_previous_bytes_and_attempts_previous_launch() {
    for (label, result, recovered) in [("ok", Outcome::Ready, false), ("skip", Outcome::Deferred, false),
        ("recover", Outcome::Failed, true), ("double", Outcome::Failed, false)] {
        let dir = std::env::temp_dir().join(format!("tw-{label}-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let dst = dir.join("topbar.exe");
        fs::write(&dst, b"previous").unwrap();
        let backup = fs::read(&dst).unwrap();
        fs::write(dir.join("topbar.exe.old"), b"stale").unwrap();
        fs::write(&dst, b"current").unwrap();
        let calls = RefCell::new(Vec::new());
        let r = activate(&dir, &dst, &backup, |restore| {
            calls.borrow_mut().push(restore);
            if restore {
                assert_eq!(fs::read(&dst).unwrap(), b"previous");
                if recovered { Outcome::Ready } else { Outcome::Failed }
            } else { result }
        });
        if result == Outcome::Failed {
            assert_eq!(r, Err(if recovered { Failure::Recovered } else { Failure::Offline }));
            assert_eq!(*calls.borrow(), [false,true]);
            assert_eq!(fs::read(&dst).unwrap(), b"previous");
        } else {
            assert_eq!(r, Ok(result));
            assert_eq!(*calls.borrow(), [false]);
            assert_eq!(fs::read(&dst).unwrap(), b"current");
        }
        fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn failed_restore_never_starts_unknown_bytes() {
    let dir = std::env::temp_dir().join(format!("tw-missing-{}", std::process::id()));
    let r = activate(&dir, &dir.join("topbar.exe"), b"old", |restore| {
        assert!(!restore);
        Outcome::Failed
    });
    assert_eq!(r, Err(Failure::Restore));
}

#[test]
fn only_acknowledgement_permits_takeover() {
    assert!(!accepted(true, 0));
    assert!(!accepted(true, 1));
    assert!(!accepted(false, 0x5752));
    assert!(accepted(true, 0x5752));
}

#[test]
fn no_session_or_old_version_fallback() {
    assert!(!may_request(false, 2, 2, true));
    assert!(!may_request(true, 0, 0, true));
    assert!(!may_request(true, 1, 2, true));
    assert!(!may_request(true, 1, 1, false));
    assert!(may_request(true, 2, 2, true));
}

#[test]
fn windows_can_launch_the_restored_program_after_a_bad_image() {
    use std::os::windows::process::CommandExt;
    let dir = std::env::temp_dir().join(format!("tw-reload-exe-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let dst = dir.join("fixture.exe");
    let previous = fs::read(std::env::current_exe().unwrap()).unwrap();
    fs::write(&dst, &previous).unwrap();
    let bad_image = dir.join("fixture.bad");
    fs::write(&bad_image, b"bad PE image").unwrap();
    swap::swap_all(&bad_image, std::slice::from_ref(&dst)).unwrap();
    let result = activate(&dir, &dst, &previous, |restoring| {
        let out = std::process::Command::new(&dst).arg("--list").creation_flags(0x0800_0000).output();
        if restoring {
            assert!(out.unwrap().status.success());
            Outcome::Ready
        } else {
            assert!(out.is_err());
            Outcome::Failed
        }
    });
    assert_eq!(result, Err(Failure::Recovered));
    assert_eq!(fs::read(&dst).unwrap(), previous);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn an_unavailable_interactive_profile_preserves_the_next_reload_opportunity() {
    assert!(defer_payload(true, false));
    assert!(!defer_payload(true, true));
    // Default-off installations retain the upstream per-file retry behavior.
    assert!(!defer_payload(false, false));
    assert!(!defer_payload(false, true));
}
