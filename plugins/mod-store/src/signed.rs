//! "Checked by a moderator": `mods/verified.txt` lists the SHA-256 of every reviewed mod file, `mods/verified.sig` is the
//! owner's ed25519 signature of its exact bytes (scripts\sign-mods.ps1, the official store key, separate from TW updates; the first
//! line keeps the two kinds of file apart). Only the public key is built in, so nobody else can mark a mod as checked.
//!
//!   winrust-mods 1
//!   <sha256 hex> <file name>
use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use sha2::{Digest, Sha256};

pub const KEY: &str = include_str!("../../rust-search/src/official-store.pub");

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

/// `mods/index.txt` signed by the owner. The first line keeps it apart from a mod list or a release manifest.
pub fn index_verified(text: &[u8], sig_hex: &str, key_hex: &str) -> bool {
    let Some(key) = unhex(key_hex).and_then(|k| VerifyingKey::from_bytes(&k.try_into().ok()?).ok()) else { return false };
    let Some(sig) = unhex(sig_hex).and_then(|s| s.try_into().ok()).map(|b: [u8; 64]| Signature::from_bytes(&b)) else { return false };
    key.verify(text, &sig).is_ok() && std::str::from_utf8(text).ok().and_then(|t| t.lines().next()).is_some_and(|l| l.trim() == "# winrust-index 1")
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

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
        assert_eq!(KEY.trim().len(), 64);
    }

    #[test]
    fn signed_index_is_domain_separated() {
        let k = SigningKey::from_bytes(&[7; 32]);
        let pubk = hex(k.verifying_key().as_bytes());
        let body = b"# winrust-index 1\na.rhai | A | does a | alice\n";
        let sig = hex(&k.sign(body).to_bytes());
        assert!(index_verified(body, &sig, &pubk));
        assert!(!index_verified(&body[1..], &sig, &pubk), "changed bytes fail");
        assert!(!index_verified(b"# not-index 1\na\n", &sig, &pubk), "changed header fails");
        assert_eq!(verified(body, &sig, &pubk), None, "an index is not a mod list");
    }

    #[test]
    fn store_uses_the_moderator_key_not_the_tw_updater() {
        let launcher_key = include_str!("../../rust-search/src/official-store.pub");
        let tw_key = include_str!("../../../update-key.pub");
        let body = include_bytes!("../../../mods/verified.txt");
        let sig = include_str!("../../../mods/verified.sig");
        assert_eq!(KEY.trim(), launcher_key.trim());
        assert_ne!(KEY.trim(), tw_key.trim());
        assert!(verified(body, sig, KEY).is_some());
        assert!(verified(body, sig, tw_key).is_none());
        assert!(verified(&body[1..], sig, KEY).is_none());
    }

    #[test]
    fn repo_index_signature_matches_when_present() {
        let d = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../mods");
        let Ok(sig) = std::fs::read_to_string(d.join("index.sig")) else { return };
        let text = std::fs::read(d.join("index.txt")).unwrap();
        assert!(index_verified(&text, &sig, KEY), "mods/index.sig does not match mods/index.txt");
    }
}
