//! Optional, cooperative reload of a small allowlist. Files and rollback stay in
//! the protected updater. The helper runs on the user's desktop, including RDP.
use super::{i18n, log, self_exe, sha256_hex, swap, targets, watch};
use std::{env, fs, path::{Path, PathBuf}};
mod plan;
mod window;
mod status;
use plan::{eligible, activate, Outcome};
pub(super) use plan::{can_activate, defer_payload};

const READY: u32 = 70;
const DEFER: u32 = 71;
const FAILED: u32 = 72;

pub(super) struct Pending {
    name: &'static str,
    dst: PathBuf,
    pid: u32,
    created: u64,
    session: u32,
    original: Vec<u8>,
}

fn session(pid: u32) -> Option<u32> {
    let mut sid = 0;
    (unsafe { windows_sys::Win32::System::RemoteDesktop::ProcessIdToSessionId(pid, &mut sid) } != 0).then_some(sid)
}

impl Pending {
    pub(super) fn prepare(enabled: bool, name: &'static str, dst: &Path, selected: Option<u32>) -> Option<Self> {
        if !eligible(enabled, name, 1) { return None; }
        let paths = targets(name);
        if paths.len() != 1 || paths[0] != dst || !dst.symlink_metadata().ok()?.is_file() { return None; }
        let wanted = dst.to_string_lossy().to_lowercase();
        let running: Vec<_> = i18n::install::running_exe_snapshot().into_iter()
            .filter(|(_, path, _)| i18n::install::matches_exe_or_old(path, &wanted)).collect();
        let [(pid, path, Some(created))] = &running[..] else { return None };
        if *path != wanted { return None; }
        let session = session(*pid).filter(|&s| s != 0)?;
        if selected.is_some_and(|sid| sid != session) { return None; }
        let original = fs::read(dst).ok().filter(|v| !v.is_empty())?;
        Some(Self { name, dst: dst.into(), pid: *pid, created: *created, session, original })
    }

    pub(super) fn run(self, work: &Path) -> Result<(), String> {
        let name = self.name;
        let staged = work.join(name);
        if !swap::same_bytes(&self.dst, &staged) { return Err(format!("{name}: staging mismatch")); }
        let digest = sha256_hex(&fs::read(staged).map_err(|e| format!("{name}: {e}"))?);
        let send = |restore: bool| {
            let verb = if restore { "resume" } else { "replace" };
            let hash = if restore { sha256_hex(&self.original) } else { digest.clone() };
            let args = format!("{verb} {name} {} {} {hash}", self.pid, self.created);
            let code = match session(std::process::id()) {
                Some(0) => watch::session_command(&self_exe(), self.session, &format!("--tw-reload {args}")),
                Some(id) if id == self.session => Some(interactive_reload(&args.split_ascii_whitespace().map(String::from).collect::<Vec<_>>()) as u32),
                _ => None,
            };
            match code {
                Some(READY) => Outcome::Ready,
                Some(FAILED) => Outcome::Failed,
                _ => Outcome::Deferred,
            }
        };
        match activate(work, &self.dst, &self.original, send) {
            Ok(outcome) => {
                log(&format!("autoupdate: {name} reload {outcome:?}"));
                Ok(())
            }
            Err(reason) => Err(format!("{name}: {}", status::message(reason))),
        }
    }
}

/// No caller-supplied paths, programs or launch arguments. The running copy is
/// matched by path, session, PID and creation time, not just the process name.
pub(crate) fn interactive_reload(args: &[String]) -> i32 {
    let [verb, name, old_pid, started, digest] = args else { return DEFER as i32 };
    let (Ok(pid), Ok(created)) = (old_pid.parse::<u32>(), started.parse::<u64>()) else { return DEFER as i32 };
    let resume = verb == "resume";
    if !eligible(true, name, 1) || (!resume && (verb != "replace" || !i18n::install::reload_enabled()))
        || !env::current_exe().is_ok_and(|p| p == self_exe())
    { return DEFER as i32; }
    let Some(sid) = session(std::process::id()).filter(|&s| s > 0) else { return DEFER as i32 };
    let dst = &targets(name)[0];
    if !fs::read(dst).is_ok_and(|data| sha256_hex(&data) == *digest) { return DEFER as i32; }
    if !resume && !window::exit_if_idle(name, dst, sid, pid, created) {
        return DEFER as i32;
    }
    if window::launch(name, dst, sid, pid) { READY as i32 } else { FAILED as i32 }
}
