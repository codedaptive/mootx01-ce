//! The export-manifest merge's cross-process lock on unix.
//!
//! This file holds one `unsafe` block, the `libc::flock` call: std's
//! `File::lock` needs a newer toolchain than the crate's rust-version.

use crate::error::VaultKitError;
use crate::io_error::io_error;
use std::fs::{File, OpenOptions};
use std::os::unix::fs::OpenOptionsExt;
use std::os::unix::io::AsRawFd;
use std::path::Path;

/// Open (creating it, mode 0600) the lock file at `path` without following a
/// link, and take `flock(LOCK_EX)` on it. The lock is held until the returned
/// file is dropped. A symbolic link at `path` is refused (ELOOP) and its
/// target is not opened.
pub(crate) fn lock_exclusive(path: &Path) -> Result<File, VaultKitError> {
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW)
        .open(path)
        .map_err(|error| io_error("Cannot open the export manifest lock", &error))?;
    // SAFETY: the descriptor is borrowed from `file`, which is open for the whole call.
    if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX) } != 0 {
        return Err(io_error("Cannot lock the export manifest", &std::io::Error::last_os_error()));
    }
    Ok(file)
}
