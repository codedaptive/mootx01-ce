//! `existing_bytes`: the export manifest's bytes, read without following a
//! link. Messages match Swift's `VaultExportManifest+Disk`.

use crate::error::VaultKitError;
use crate::io_error::io_error;
use crate::lstat_type::lstat_type;
use std::io::{self, Read};
use std::path::Path;

/// The manifest's bytes at `path`, or `None` when absent. A symbolic link (live
/// or broken) or a non-regular file at the path is refused.
pub(crate) fn existing_bytes(path: &Path) -> Result<Option<Vec<u8>>, VaultKitError> {
    match lstat_type(path)? {
        None => return Ok(None),
        Some(kind) if kind.is_symlink() => {
            return Err(VaultKitError::AdapterError("The export manifest path is a symbolic link".to_owned()))
        }
        Some(kind) if !kind.is_file() => {
            return Err(VaultKitError::AdapterError("The export manifest path is not a regular file".to_owned()))
        }
        Some(_) => {}
    }
    let mut file = open_no_follow(path).map_err(|error| io_error("Cannot open the export manifest", &error))?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)
        .map_err(|_| VaultKitError::AdapterError("Cannot read the export manifest".to_owned()))?;
    Ok(Some(bytes))
}

#[cfg(unix)]
fn open_no_follow(path: &Path) -> io::Result<std::fs::File> {
    use std::os::unix::fs::OpenOptionsExt;
    std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW).open(path)
}

/// Opens a final link as itself and refuses it, so a link planted after
/// `existing_bytes`'s type check is refused as unix's `O_NOFOLLOW` open refuses
/// it: "Cannot open the export manifest: Too many levels of symbolic links".
#[cfg(windows)]
fn open_no_follow(path: &Path) -> io::Result<std::fs::File> {
    use crate::linked_path_detail::LINKED_PATH_DETAIL;
    use crate::windows_merge_lock_api::WindowsMergeLockApi;
    use std::os::windows::fs::OpenOptionsExt;
    let file = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(WindowsMergeLockApi::FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)?;
    if file.metadata()?.file_type().is_symlink() {
        return Err(io::Error::new(io::ErrorKind::Other, LINKED_PATH_DETAIL));
    }
    Ok(file)
}

/// Without a no-follow open, a link planted between `existing_bytes`'s type
/// check and this open is followed: the check narrows the window, it does not
/// close it. The merge, which writes, refuses on these platforms instead.
#[cfg(not(any(unix, windows)))]
fn open_no_follow(path: &Path) -> io::Result<std::fs::File> {
    std::fs::File::open(path)
}
