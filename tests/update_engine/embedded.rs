//! Exercise the embedded payload retry path with temporary files and injected callbacks.
use super::{engine::{apply_targets, needs_update}, manifest::sha256_hex};
use std::{fs, path::{Path, PathBuf}};
use winrust_common::tf;

/// Stage 2 after from_self has checked the launcher and version. Only record completion
/// when all file updates succeeded and the user-owned widget could be checked.
pub(crate) fn apply_embedded(
    work: &Path,
    own: &str,
    payload: &[(&str, &[u8])],
    targets: impl Fn(&str) -> Vec<PathBuf>,
    place_missing: &impl Fn(&Path, &Path) -> Result<(), String>,
    update_widget: impl FnOnce() -> Option<Result<bool, String>>,
    write_markers: impl FnOnce() -> Result<(), String>,
) -> Result<String, String> {
    let (mut done, mut errs) = (vec![], vec![]);
    for (name, bytes) in payload {
        let sha = sha256_hex(bytes);
        let mut stale = vec![];
        let mut read_err = false;
        for t in targets(name) {
            match needs_update(name, &t, &sha) {
                Ok(true) => stale.push(t),
                Ok(false) => {}
                Err(e) => {
                    errs.push(e);
                    read_err = true;
                }
            }
        }
        if read_err || stale.is_empty() {
            continue;
        }
        let tmp = work.join(name);
        match fs::write(&tmp, bytes).map_err(|e| format!("{name}: {e}")).and_then(|_| apply_targets(&tmp, &stale, place_missing)) {
            Ok(()) => done.push(*name),
            Err(e) => errs.push(e),
        }
    }
    let widget = update_widget();
    match &widget {
        Some(Ok(true)) => done.push("view-bar-spotify.exe"),
        Some(Err(e)) => errs.push(e.clone()),
        _ => {}
    }
    let msg = if done.is_empty() { String::new() } else { tf!("{own}: обновлено {}", "{own}: updated {}", ar: "{own}: حُدّث {}", ja: "{own}: {} を更新しました", pt: "{own}: atualizado {}", zh: "{own}：已更新 {}", es: "{own}: actualizado {}", de: "{own}: {} aktualisiert", fr: "{own} : {} mis à jour", tr: "{own}: {} güncellendi", tw: "{own}：已更新 {}", uk: "{own}: оновлено {}", pl: "{own}: zaktualizowano {}", done.join(", ")) };
    if errs.is_empty() {
        if widget.is_some() { // else the next run looks again
            if let Err(e) = write_markers() {
                return Err(if msg.is_empty() { e } else { format!("{msg}; {e}") });
            }
        }
        Ok(msg)
    } else if msg.is_empty() {
        Err(format!("{own}: {}", errs.join("; ")))
    } else {
        Err(format!("{msg}; {}", errs.join("; ")))
    }
}
