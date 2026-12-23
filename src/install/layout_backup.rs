use std::{fs, io::{self, Write}, path::{Path, PathBuf}};
pub(crate) fn snapshot(src: &Path) -> io::Result<Option<PathBuf>> {
    let bytes = match fs::read(src) {
        Ok(data) => data,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos();
    let dst = src.with_file_name(format!("desktop-icons-{stamp}.bak"));
    let mut file = fs::OpenOptions::new().write(true).create_new(true).open(&dst)?;
    file.write_all(&bytes)?;
    file.sync_all()?;
    if fs::read(&dst)? != bytes { return Err(io::Error::other("layout backup mismatch")); }
    Ok(Some(dst))
}
#[cfg(test)]
mod tests {
    #[test]
    fn layout_backup_survives_replacement() {
        let dir = std::env::temp_dir().join(format!("wr-layout-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let src = dir.join("desktop-icons.txt");
        std::fs::write(&src, b"0\t91\tExample").unwrap();
        let dst = super::snapshot(&src).unwrap().unwrap();
        std::fs::write(&src, b"changed").unwrap();
        assert_eq!(std::fs::read(&dst).unwrap(), b"0\t91\tExample");
        std::fs::remove_file(src).unwrap();
        std::fs::remove_file(dst).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
}
