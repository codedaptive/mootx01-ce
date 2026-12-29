//! `lstat_type`: what is at a path, links not followed. Messages match Swift's
//! `VaultExportManifest+Disk`.

use crate::error::VaultKitError;
use crate::io_error::io_error;
use std::fs::FileType;
use std::io;
use std::path::Path;

/// The type of what is at `path`, links not followed, or `None` when nothing is there.
pub(crate) fn lstat_type(path: &Path) -> Result<Option<FileType>, VaultKitError> {
    match std::fs::symlink_metadata(path) {
        Ok(metadata) => Ok(Some(metadata.file_type())),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            Err(io_error(&format!("Cannot inspect {name}"), &error))
        }
    }
}
