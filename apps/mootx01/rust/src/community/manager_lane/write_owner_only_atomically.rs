//! `write_owner_only_atomically`: atomic owner-only writes for the manager
//! lane's secret files and port files.

use super::manager_lane_file_error::ManagerLaneFileError;
use crate::core::create_owner_only::create_owner_only;
use std::fs;
use std::io::{self, Write};
use std::path::Path;
use uuid::Uuid;

/// The call name a failed temp-file create reports. Unix: the open is the
/// call that failed. Windows: "owner-only access list", the name the
/// start-failure line prints for a failed owner-only create.
#[cfg(unix)]
const CREATE_CALL: &str = "open";
#[cfg(windows)]
const CREATE_CALL: &str = "owner-only access list";

/// Writes `bytes` to `path` atomically: a uniquely named temp file in
/// `path`'s own folder, created new and owner-only from the start (Linux and
/// macOS: mode 0600, and a link at the temp path is refused; Windows:
/// PersistenceKit's owner-only create, which gives the file an access list
/// naming only this user at creation and refuses a volume that keeps no
/// access lists), written, flushed to disk, then renamed over `path`. The
/// temp file is removed on any failure. The unique name means a temp left by
/// a crash never blocks a later write.
pub fn write_owner_only_atomically(path: &Path, bytes: &[u8]) -> Result<(), ManagerLaneFileError> {
    let name = path
        .file_name()
        .ok_or_else(|| ManagerLaneFileError::io("open", &io::ErrorKind::InvalidInput.into()))?;
    let temp = path.with_file_name(format!(".{}.{}.tmp", name.to_string_lossy(), Uuid::new_v4()));
    let mut file = create_owner_only(&temp).map_err(|error| ManagerLaneFileError::io(CREATE_CALL, &error))?;
    let written = file
        .write_all(bytes)
        .map_err(|error| ManagerLaneFileError::io("write", &error))
        .and_then(|()| file.sync_all().map_err(|error| ManagerLaneFileError::io("fsync", &error)));
    drop(file);
    let result = written.and_then(|()| fs::rename(&temp, path).map_err(|error| ManagerLaneFileError::io("rename", &error)));
    if result.is_err() {
        // The write already failed; a temp that cannot be removed changes nothing the caller can act on.
        let _ = fs::remove_file(&temp);
    }
    result
}
