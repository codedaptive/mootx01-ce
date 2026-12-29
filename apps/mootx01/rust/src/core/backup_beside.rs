use std::path::{Path, PathBuf};

use crate::core::civil_from_days::civil_from_days;

pub(crate) fn backup_beside(path: &Path, marker: &str, unix_secs: u64) -> std::io::Result<Option<PathBuf>> {
    if !path.exists() {
        return Ok(None);
    }
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let backup = path.with_file_name(format!("{name}.{marker}-{}", stamp(unix_secs)));
    if backup.exists() {
        return Ok(Some(backup));
    }
    if path.is_dir() {
        copy_dir_recursive(path, &backup)?;
    } else {
        std::fs::copy(path, &backup)?;
    }
    Ok(Some(backup))
}

fn stamp(unix_secs: u64) -> String {
    let (y, m, d) = civil_from_days((unix_secs / 86_400) as i64);
    let rem = unix_secs % 86_400;
    let (hh, mm, ss) = (rem / 3600, (rem % 3600) / 60, rem % 60);
    format!("{y:04}{m:02}{d:02}-{hh:02}{mm:02}{ss:02}")
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dst)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let from = entry.path();
        let to = dst.join(entry.file_name());
        if from.is_dir() {
            copy_dir_recursive(&from, &to)?;
        } else {
            std::fs::copy(&from, &to)?;
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "backup_beside_tests.rs"]
mod tests;
