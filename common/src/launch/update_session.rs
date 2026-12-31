//! Desktop selection for the updater only. Never use a disconnected session for a scheduled update.
use std::ptr::null_mut;
use windows_sys::Win32::System::RemoteDesktop::{
    ProcessIdToSessionId, WTSActive, WTSClientProtocolType, WTSEnumerateSessionsW,
    WTSFreeMemory, WTSGetActiveConsoleSessionId, WTSQuerySessionInformationW, WTS_PROTOCOL_TYPE_RDP,
};

fn select(console: u32, active: &[u32], protocol: impl FnOnce(u32) -> Option<u16>) -> Option<u32> {
    let &[id] = active else { return None };
    if id == 0 || id == u32::MAX || console == u32::MAX {
        return None; // services or a console transition
    }
    if id == console || u32::from(protocol(id)?) == WTS_PROTOCOL_TYPE_RDP { Some(id) } else { None }
}

fn client_protocol(id: u32) -> Option<u16> {
    let mut data = null_mut();
    let mut bytes = 0;
    unsafe {
        if WTSQuerySessionInformationW(null_mut(), id, WTSClientProtocolType, &mut data, &mut bytes) == 0 || data.is_null() {
            return None;
        }
        // WTSClientProtocolType returns a USHORT, not a string.
        let value = (bytes >= 2).then(|| data.read_unaligned());
        WTSFreeMemory(data.cast());
        value
    }
}

pub(super) fn current() -> Option<u32> {
    let mut sid = 0;
    (unsafe { ProcessIdToSessionId(std::process::id(), &mut sid) } != 0).then_some(sid)
}

/// Only an unambiguous active desktop can receive scheduled update work.
pub fn active_update_session() -> Option<u32> {
    let mut sessions = null_mut();
    let mut count = 0;
    unsafe {
        let console = WTSGetActiveConsoleSessionId();
        if WTSEnumerateSessionsW(null_mut(), 0, 1, &mut sessions, &mut count) == 0 || sessions.is_null() {
            return None;
        }
        let active: Vec<_> = std::slice::from_raw_parts(sessions, count as usize).iter()
            .filter(|s| s.State == WTSActive).map(|s| s.SessionId).collect();
        WTSFreeMemory(sessions.cast());
        select(console, &active, client_protocol)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires an active Remote Desktop connection"]
    fn live_rdp_is_the_only_active_desktop() {
        let id = current().unwrap();
        assert_eq!(client_protocol(id), Some(2));
        assert_eq!(active_update_session(), Some(id));
        let session = super::super::with_update_profile(|sid, profile| {
            assert_eq!(profile, std::path::PathBuf::from(std::env::var_os("USERPROFILE").unwrap()));
            sid
        });
        assert_eq!(session, Some(id));
    }

    #[test]
    fn connected_empty_console_with_a_single_active_rdp() {
        // The console was Connected, not Active, so only the RDP id is in this list.
        assert_eq!(select(4, &[1], |_| Some(2)), Some(1));
    }

    #[test]
    fn keep_the_local_desktop_and_defer_on_ambiguous_or_unknown_sessions() {
        assert_eq!(select(4, &[4], |_| Some(0)), Some(4));
        for ids in [&[][..], &[1, 2], &[4, 1], &[0], &[u32::MAX]] {
            assert_eq!(select(4, ids, |_| Some(2)), None);
        }
        assert_eq!(select(4, &[1], |_| None), None);
        assert_eq!(select(4, &[1], |_| Some(1)), None);
        assert_eq!(select(4, &[1], |_| Some(0)), None);
        assert_eq!(select(u32::MAX, &[1], |_| Some(2)), None);
    }
}
