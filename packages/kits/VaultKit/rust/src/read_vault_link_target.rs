//! `read_vault_link_target`: the target text of a link at one name under an
//! open vault folder, links never followed. On unix it holds the `unsafe`
//! `readlinkat` call: std reads a link only by path.
//! One file: its two definitions are one symbol, a unix and a non-unix `cfg` arm.

use crate::vault_dir::VaultDir;
use std::ffi::OsStr;
use std::path::PathBuf;

/// `readlinkat(parent, name)`: the target of the link `name` as written, read
/// relative to the parent's descriptor; nothing is followed. `None` when the
/// read fails (`name` is not a link, holds a NUL byte, or is missing) or the
/// target fills the whole `PATH_MAX` buffer, so it may be cut.
#[cfg(unix)]
pub(crate) fn read_vault_link_target(parent: &VaultDir, name: &OsStr) -> Option<PathBuf> {
    use std::ffi::{CString, OsString};
    use std::os::fd::AsRawFd;
    use std::os::unix::ffi::{OsStrExt, OsStringExt};

    let c_name = CString::new(name.as_bytes()).ok()?;
    let mut buffer = vec![0u8; libc::PATH_MAX as usize];
    // SAFETY: the descriptor is borrowed from `parent`, open for the whole
    // call; `c_name` is NUL-terminated and `buffer` holds `buffer.len()`
    // writable bytes, both outliving the call.
    let length = unsafe { libc::readlinkat(parent.fd.as_raw_fd(), c_name.as_ptr(), buffer.as_mut_ptr().cast(), buffer.len()) };
    // A negative result is a failure; a full buffer may be a cut target.
    let length = usize::try_from(length).ok().filter(|&length| length < buffer.len())?;
    buffer.truncate(length);
    Some(PathBuf::from(OsString::from_vec(buffer)))
}

/// Off unix the link is read by path (`std::fs::read_link`); `None` when that
/// fails. This arm cannot be built or tested on the macOS machine this crate
/// is developed on.
#[cfg(not(unix))]
pub(crate) fn read_vault_link_target(parent: &VaultDir, name: &OsStr) -> Option<PathBuf> {
    std::fs::read_link(parent.path.join(name)).ok()
}
