use super::swap;
use std::{fs, path::Path};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome { Ready, Deferred, Failed }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure { Recovered, Offline, Restore }

/// Only already-running tray components can agree to an idle reload.
pub fn eligible(enabled: bool, name: &str, instances: usize) -> bool {
    enabled && instances == 1 && matches!(name, "topbar.exe" | "rs-launcher.exe" | "almanac.exe")
}

pub fn can_activate(enabled: bool, complete: bool, widget_checked: bool, changed: bool) -> bool {
    enabled && complete && widget_checked && changed
}

/// Keep the exact pre-swap image independent of the generic .old sweep.
/// A refusal is not a crash. Recovery is for a failed launch after an acknowledged exit.
pub fn activate(work: &Path, dst: &Path, backup: &[u8], launch: impl Fn(bool) -> Outcome) -> Result<Outcome, Failure> {
    match launch(false) {
        Outcome::Failed => {
            let tmp = work.join("restore-component.bin");
            if backup.is_empty() || fs::write(&tmp, backup).is_err()
                || swap::swap_all(&tmp, std::slice::from_ref(&dst.to_path_buf())).is_err()
                || fs::read(dst).as_deref().ok() != Some(backup)
            {
                return Err(Failure::Restore);
            }
            if launch(true) == Outcome::Ready { Err(Failure::Recovered) } else { Err(Failure::Offline) }
        }
        ok => Ok(ok),
    }
}

pub fn accepted(sent: bool, reply: usize) -> bool { sent && reply == 0x5752 }
pub fn may_request(active: bool, ours: u32, theirs: u32, correct: bool) -> bool {
    active && ours != 0 && ours == theirs && correct
}

/// A SYSTEM task may have no desktop profile while the only user is on RDP.
/// Keep the old images in place so a later check still sees the change.
pub fn defer_payload(reload: bool, profile_checked: bool) -> bool { reload && !profile_checked }
