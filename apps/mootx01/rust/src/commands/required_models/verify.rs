//! commands/required_models/verify.rs — why a package directory does not verify against its pins.

use std::path::Path;

use super::{directory_digest, Package};

/// Why the package at `directory` does not verify, or `None` when every pin
/// holds: each pinned file is a regular file (not a link) of the pinned
/// sha256, each pinned directory a directory of the pinned digest. Files the
/// list does not pin are allowed.
pub fn verify(package: &Package, directory: &Path) -> Option<String> {
    match std::fs::symlink_metadata(directory) {
        Ok(meta) if meta.file_type().is_dir() => {}
        _ => return Some(format!("{} is not a directory", directory.display())),
    }
    for pin in &package.pins {
        let path = pin.path.split('/').fold(directory.to_path_buf(), |acc, part| acc.join(part));
        let Ok(meta) = std::fs::symlink_metadata(&path) else { return Some(format!("{} is missing", pin.path)) };
        let digest = if pin.is_directory {
            if !meta.file_type().is_dir() { return Some(format!("{} is not a directory", pin.path)); }
            directory_digest(&path)
        } else {
            if !meta.file_type().is_file() { return Some(format!("{} is not a regular file", pin.path)); }
            crate::core::release::sha256_hex(&path).map_err(|e| e.to_string())
        };
        match digest {
            Err(reason) => return Some(format!("{} could not be read: {reason}", pin.path)),
            Ok(d) if d != pin.sha256 => {
                let what = if pin.is_directory { "digest" } else { "sha256" };
                return Some(format!("{} {what} {d} differs from the list's {}", pin.path, pin.sha256));
            }
            Ok(_) => {}
        }
    }
    None
}
