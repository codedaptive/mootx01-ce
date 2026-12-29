//! The export manifest's atomic replace (unix and Windows).

use crate::error::VaultKitError;
use crate::io_error::io_error;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;
use uuid::Uuid;

/// Write `data` to a new temporary file in `directory`, sync it to disk, and
/// rename it over `path`. The temporary file is created exclusively and a link
/// at its name is never followed: on unix with `O_NOFOLLOW`, mode 0644; on
/// Windows with `CREATE_NEW`, which fails on any existing entry, a link
/// included, and `FILE_FLAG_OPEN_REPARSE_POINT`. The temporary file is removed
/// when any step after its creation fails.
pub(crate) fn replace(path: &Path, data: &[u8], directory: &Path) -> Result<(), VaultKitError> {
    let temp = directory.join(format!("export-manifest.json.{:X}.tmp", Uuid::new_v4()));
    let mut file = temp_file_options()
        .open(&temp)
        .map_err(|error| io_error("Cannot create the export manifest's temporary file", &error))?;
    let written = file.write_all(data).and_then(|()| file.sync_all());
    drop(file);
    let result = match written {
        Err(_) => Err(VaultKitError::AdapterError("Cannot write the export manifest".to_owned())),
        Ok(()) => std::fs::rename(&temp, path).map_err(|error| io_error("Cannot replace the export manifest", &error)),
    };
    if result.is_err() {
        // The write already failed; a failed cleanup must not replace that error.
        let _ = std::fs::remove_file(&temp);
    }
    result
}

#[cfg(unix)]
fn temp_file_options() -> OpenOptions {
    use std::os::unix::fs::OpenOptionsExt;
    let mut options = OpenOptions::new();
    options.write(true).create_new(true).mode(0o644).custom_flags(libc::O_NOFOLLOW);
    options
}

#[cfg(windows)]
fn temp_file_options() -> OpenOptions {
    use crate::windows_merge_lock_api::WindowsMergeLockApi;
    use std::os::windows::fs::OpenOptionsExt;
    let mut options = OpenOptions::new();
    options.write(true).create_new(true).custom_flags(WindowsMergeLockApi::FILE_FLAG_OPEN_REPARSE_POINT);
    options
}
