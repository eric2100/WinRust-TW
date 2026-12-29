//! "Checked by a moderator": `mods/verified.txt` lists the SHA-256 of every reviewed mod file, `mods/verified.sig` is the
//! owner's ed25519 signature of its exact bytes (scripts\sign-mods.ps1; the first
//! line keeps the two kinds of file apart). Only the public key is built in, so nobody else can mark a mod as checked.
//!
//!   winrust-mods 1
//!   <sha256 hex> <file name>
use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use sha2::{Digest, Sha256};

// Pin the official store key independently of the TW updater (HuhDept/WinRust ce46f178).
pub const STORE_KEY: &str = include_str!("official-store.pub");

pub fn sha256_hex(b: &[u8]) -> String {
    Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect()
}

fn unhex(s: &str) -> Option<Vec<u8>> {
    let s = s.trim();
    s.len().is_multiple_of(2).then_some(())?;
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(s.get(i..i + 2)?, 16).ok()).collect()
}

/// (sha256, file) pairs of a correctly signed list; None when the signature or the format is wrong.
pub fn verified(text: &[u8], sig_hex: &str, key_hex: &str) -> Option<Vec<(String, String)>> {
    let key = VerifyingKey::from_bytes(&unhex(key_hex)?.try_into().ok()?).ok()?;
    let sig = Signature::from_bytes(&unhex(sig_hex)?.try_into().ok()?);
    key.verify(text, &sig).ok()?;
    let t = std::str::from_utf8(text).ok()?;
    let mut lines = t.lines();
    (lines.next()?.trim() == "winrust-mods 1").then_some(())?;
    Some(lines.filter_map(|l| l.split_once(' ').map(|(h, f)| (h.trim().to_ascii_lowercase(), f.trim().to_string()))).filter(|(h, f)| h.len() == 64 && !f.is_empty()).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    // Official HuhDept/WinRust catalog at b407cb12, preserved byte-for-byte.
    #[test]
    fn official_catalog_uses_store_key_only() {
        let body = b"winrust-mods 1\nbdcfe2152d1036bcc7e5d3b8413d9a1c6460fbdd79590764d56e566b6574ca2e agent-status.rhai\ne79aa993cad1f25647bc343b471ac352604e2cbc9d3442695de6fb37bf932d10 resource-monitor.rhai\n";
        let sig = "1216620f0abfe5d75fe0668910816b435484af012b779bafa76ed20ad92fb61b11cc7e5488ef5bf9a5acd1be86a268815abf4be945adb2573799755fb71da70b";
        let entries = verified(body, sig, STORE_KEY).expect("official store signature");
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].1, "agent-status.rhai");
        assert_eq!(entries[1].1, "resource-monitor.rhai");
        assert!(!entries.iter().any(|(_, name)| name == "tianyungong.rhai"));
        let updater = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../update-key.pub"));
        assert!(verified(body, sig, updater).is_none());
        assert!(verified(&body[1..], sig, STORE_KEY).is_none());
        assert!(verified(body, "invalid", STORE_KEY).is_none());
    }

    fn hex(b: &[u8]) -> String {
        b.iter().map(|x| format!("{x:02x}")).collect()
    }

    #[test]
    fn signed_list() {
        let k = SigningKey::from_bytes(&[7; 32]);
        let pubk = hex(k.verifying_key().as_bytes());
        let body = format!("winrust-mods 1\n{} terminal.txt\n", sha256_hex(b"hotkey Win+T = wt"));
        let sig = hex(&k.sign(body.as_bytes()).to_bytes());
        let v = verified(body.as_bytes(), &sig, &pubk).unwrap();
        assert_eq!(v, vec![(sha256_hex(b"hotkey Win+T = wt"), "terminal.txt".into())]);
        let mut bad = body.clone().into_bytes();
        bad[20] ^= 1;
        assert!(verified(&bad, &sig, &pubk).is_none(), "a changed byte fails");
        let other = hex(SigningKey::from_bytes(&[8; 32]).verifying_key().as_bytes());
        assert!(verified(body.as_bytes(), &sig, &other).is_none(), "another key fails");
        let manifest = "winrust-manifest 1\n";
        assert!(verified(manifest.as_bytes(), &hex(&k.sign(manifest.as_bytes()).to_bytes()), &pubk).is_none(), "a release manifest is not a mod list");
        assert_eq!(STORE_KEY.trim().len(), 64);
    }
}
