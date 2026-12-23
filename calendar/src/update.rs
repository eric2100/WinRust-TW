use super::*;
use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    os::windows::{fs::MetadataExt, process::CommandExt},
    process::{Command, Stdio},
    time::{Duration as Span, Instant},
};
pub const CURRENT: &str = env!("CARGO_PKG_VERSION");
const REPO: &str = "eric2100/WinRust-R5-Private";
const LIMIT: usize = 32 * 1024 * 1024;
type R<T> = io::Result<T>;
fn bad() -> io::Error {
    io::ErrorKind::InvalidData.into()
}
pub fn version(v: &str) -> Option<[u32; 5]> {
    if matches!(v, "5.0.0" | "5.0.1" | "5.0.2") {
        return Some([0, 5, 0, 0, (v.as_bytes()[4] - b'0') as u32]);
    }
    let (left, right) = v.split_once('-')?;
    let nums = left
        .split('.')
        .chain([right])
        .map(|p| p.parse::<u32>().ok())
        .collect::<Option<Vec<_>>>()?;
    let [a, b, c, d] = nums[..] else { return None };
    (v == format!("{a}.{b}.{c}-{d}") && (1..=65535).contains(&d)).then_some([1, a, b, c, d])
}
fn hash(data: &[u8]) -> String {
    format!("{:X}", Sha256::digest(data))
}
fn signature(v: &str, data: &[u8], sig: &[u8]) -> R<()> {
    let n = STANDARD
        .decode(include_str!("../modulus.txt"))
        .map_err(|_| bad())?;
    let sig = STANDARD
        .decode(std::str::from_utf8(sig).map_err(|_| bad())?.trim())
        .map_err(|_| bad())?;
    let key = ring::signature::RsaPublicKeyComponents {
        n: &n[..],
        e: &[1u8, 0, 1][..],
    };
    key.verify(
        &ring::signature::RSA_PKCS1_2048_8192_SHA256,
        format!("{REPO}\n{v}\n{}", hash(data)).as_bytes(),
        &sig,
    )
    .map_err(|_| bad())
}
fn wait(p: &mut std::process::Child) -> R<()> {
    let start = Instant::now();
    loop {
        if let Some(s) = p.try_wait()? {
            return if s.success() { Ok(()) } else { Err(bad()) };
        }
        if start.elapsed() > Span::from_secs(20) {
            let _ = p.kill();
            let _ = p.wait();
            return Err(io::ErrorKind::TimedOut.into());
        }
        std::thread::sleep(Span::from_millis(80));
    }
}
fn token() -> R<String> {
    let bin = Path::new(r"C:\Program Files\Git\mingw64\bin");
    let mut p = Command::new(bin.join("git-credential-manager.exe"))
        .current_dir(bin)
        .arg("get")
        .env("GCM_INTERACTIVE", "never")
        .env("GIT_TERMINAL_PROMPT", "0")
        .creation_flags(0x08000000)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    p.stdin
        .take()
        .ok_or_else(bad)?
        .write_all(b"protocol=https\nhost=github.com\n\n")?;
    wait(&mut p)?;
    let mut s = String::new();
    p.stdout.take().ok_or_else(bad)?.read_to_string(&mut s)?;
    s.lines()
        .find_map(|l| l.strip_prefix("password="))
        .filter(|v| !v.is_empty())
        .map(String::from)
        .ok_or_else(bad)
}
fn get(asset: Option<u64>, limit: usize) -> R<Vec<u8>> {
    let agent = ureq::AgentBuilder::new()
        .redirects(0)
        .timeout(Span::from_secs(20))
        .build();
    let mut url = format!(
        "https://api.github.com/repos/{REPO}/releases/{}",
        asset.map_or("latest".into(), |id| format!("assets/{id}"))
    );
    for i in 0..3 {
        let mut req = agent.get(&url).set("User-Agent", "WinRust-LunarClock").set(
            "Accept",
            if asset.is_some() {
                "application/octet-stream"
            } else {
                "application/vnd.github+json"
            },
        );
        if i == 0 {
            req = req.set("Authorization", &format!("Bearer {}", token()?));
        }
        let res = req.call().map_err(|_| bad())?;
        if res.status() == 302 && asset.is_some() {
            let loc = res.header("Location").ok_or_else(bad)?;
            let host = loc
                .strip_prefix("https://")
                .and_then(|x| x.split_once('/'))
                .ok_or_else(bad)?
                .0;
            if !host.ends_with(".githubusercontent.com")
                || !host
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b".-".contains(&b))
            {
                return Err(bad());
            }
            url = loc.to_owned();
            continue;
        }
        if res.status() != 200 {
            return Err(bad());
        }
        let mut data = Vec::new();
        res.into_reader()
            .take(limit as u64 + 1)
            .read_to_end(&mut data)?;
        if data.is_empty() || data.len() > limit {
            return Err(bad());
        }
        return Ok(data);
    }
    Err(bad())
}
pub fn latest() -> R<(String, Value)> {
    let r: Value = serde_json::from_slice(&get(None, 1048576)?)?;
    let tag = r["tag_name"]
        .as_str()
        .and_then(|v| v.strip_prefix('v'))
        .ok_or_else(bad)?;
    if version(tag).is_none() || r["draft"] != false || r["prerelease"] != false {
        return Err(bad());
    }
    Ok((tag.to_string(), r))
}
fn named(exe: &Path, tail: &str) -> PathBuf {
    let mut s = exe.as_os_str().to_owned();
    s.push(tail);
    s.into()
}
fn record(target: &Path) -> R<(String, PathBuf, String)> {
    let p = named(target, ".previous");
    if p.metadata()?.len() > 512 {
        return Err(bad());
    }
    let text = fs::read_to_string(p)?;
    let lines = text
        .trim_start_matches('\u{feff}')
        .lines()
        .collect::<Vec<_>>();
    let [v, k, h] = lines[..] else {
        return Err(bad());
    };
    if version(v).is_none()
        || k.len() != 32
        || !k.bytes().all(|b| b.is_ascii_hexdigit())
        || h.len() != 64
    {
        return Err(bad());
    }
    Ok((v.into(), named(target, &format!(".{v}.{k}.bak")), h.into()))
}
pub fn previous() -> Option<String> {
    record(&std::env::current_exe().ok()?).ok().map(|v| v.0)
}
fn swap(target: &Path, v: &str, data: &[u8], restore: bool) -> R<()> {
    if data.is_empty() || data.len() > LIMIT || version(v).is_none() {
        return Err(bad());
    }
    let id = format!(
        "{:032x}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|_| bad())?
            .as_nanos()
    );
    let stage = named(target, &format!(".{id}.new"));
    let backup = named(target, &format!(".{CURRENT}.{id}.bak"));
    let meta = named(target, ".previous");
    let old = hash(&fs::read(target)?);
    let expected = hash(data);
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&stage)?;
    f.write_all(data)?;
    f.sync_all()?;
    drop(f);
    if hash(&fs::read(&stage)?) != expected {
        return Err(bad());
    }
    fs::rename(target, &backup)?;
    let result = (|| {
        if hash(&fs::read(&backup)?) != old {
            return Err(bad());
        }
        fs::rename(&stage, target)?;
        if !restore
            || expected != "ACAA8299219F7472361F664E195E8B96CCA7313892CDEBEF3A4B815093321AD9"
        {
            let mut probe = Command::new(target)
                .args(["--calendar-probe", v])
                .current_dir(target.parent().ok_or_else(bad)?)
                .creation_flags(0x08000000)
                .spawn()?;
            wait(&mut probe)?;
            if hash(&fs::read(target)?) != expected {
                return Err(bad());
            }
        }
        if restore {
            fs::remove_file(meta)?
        } else {
            let mut f = fs::OpenOptions::new()
                .create_new(true)
                .write(true)
                .open(&stage)?;
            write!(f, "{CURRENT}\n{id}\n{old}\n")?;
            f.sync_all()?;
            drop(f);
            fs::rename(&stage, meta)?
        }
        Ok(())
    })();
    if result.is_err() {
        if target.exists() {
            fs::rename(target, named(target, &format!(".{id}.failed")))?
        }
        fs::rename(&backup, target)?;
        if hash(&fs::read(target)?) != old {
            return Err(bad());
        }
    }
    result
}
pub fn run(target: &Path, v: &str, restore: bool) -> R<()> {
    if restore {
        let (old, p, h) = record(target)?;
        let m = p.symlink_metadata()?;
        if old != v || m.len() > LIMIT as u64 || m.file_attributes() & 0x400 != 0 {
            return Err(bad());
        }
        let data = fs::read(p)?;
        if hash(&data) != h {
            return Err(bad());
        }
        return swap(target, v, &data, true);
    }
    if version(v) <= version(CURRENT) {
        return Err(bad());
    }
    let (tag, r) = latest()?;
    if tag != v {
        return Err(bad());
    }
    let fetch = |s: &str, limit| {
        let mut it = r["assets"]
            .as_array()
            .ok_or_else(bad)?
            .iter()
            .filter(|a| a["name"] == s);
        let id = it.next().and_then(|a| a["id"].as_u64()).ok_or_else(bad)?;
        if id == 0 || it.next().is_some() {
            return Err(bad());
        }
        get(Some(id), limit)
    };
    let name = format!("TianYunGong-Calendar-{v}.exe");
    let sig = fetch(&format!("{name}.sig"), 2048)?;
    let data = fetch(&name, LIMIT)?;
    signature(v, &data, &sig)?;
    swap(target, v, &data, false)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unsigned_and_rollback() {
        assert!(signature("0.8.8-7", b"wrong", b"AAAA").is_err());
        let folder = root().join("swap");
        fs::create_dir_all(&folder).unwrap();
        let target = folder.join("fixture.exe");
        fs::write(&target, b"old").unwrap();
        assert!(swap(&target, "0.8.8-7", b"not an executable", false).is_err());
        assert_eq!(fs::read(&target).unwrap(), b"old");
        assert!(run(&target, CURRENT, false).is_err());
    }

    #[test]
    #[ignore = "requires a locally signed QA release and previous executable"]
    fn signed_upgrade_restore() {
        let target_dir = root().join("roundtrip");
        fs::create_dir_all(&target_dir).unwrap();
        let target = target_dir.join("almanac.exe");
        let source = PathBuf::from(std::env::var_os("WR_SIGNED_QA").unwrap());
        let data = fs::read(&source).unwrap();
        let sig = fs::read(named(&source, ".sig")).unwrap();
        signature(CURRENT, &data, &sig).unwrap();
        let mut invalid = data.clone();
        invalid[123] ^= 1;
        assert!(signature(CURRENT, &invalid, &sig).is_err());
        let old = fs::read(std::env::var_os("WR_OLD_QA").unwrap()).unwrap();
        fs::write(&target, &old).unwrap();
        swap(&target, CURRENT, &data, false).unwrap();
        assert_eq!(hash(&fs::read(&target).unwrap()), hash(&data));
        let (_, backup, _) = record(&target).unwrap();
        let rec = named(&target, ".previous");
        let meta = fs::read_to_string(&rec)
            .unwrap()
            .replacen(CURRENT, "0.8.8-6", 1);
        fs::write(&rec, meta).unwrap();
        let (_, prior, _) = record(&target).unwrap();
        fs::rename(backup, &prior).unwrap();
        fs::write(&prior, b"damaged").unwrap();
        assert!(run(&target, "0.8.8-6", true).is_err());
        fs::write(&prior, &old).unwrap();
        run(&target, "0.8.8-6", true).unwrap();
        assert_eq!(hash(&fs::read(target).unwrap()), hash(&old));
    }
}
