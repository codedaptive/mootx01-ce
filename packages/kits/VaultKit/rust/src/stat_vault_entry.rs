//! `stat_vault_entry`: what is at one name under an open vault folder, links
//! not followed (unix). Holds two `unsafe` blocks, the `fstatat` call and the
//! read of the `stat` it filled: std has no call that inspects a name relative
//! to a folder descriptor.

use crate::vault_dir::VaultDir;
use std::ffi::{CString, OsStr};
use std::io;
use std::os::fd::AsRawFd;
use std::os::unix::ffi::OsStrExt;

/// `fstatat(dir, name, AT_SYMLINK_NOFOLLOW)`: a link is described as itself.
/// `"."` describes the folder itself. A name holding a NUL byte is
/// `InvalidInput`; any other failure is the call's own error.
pub(crate) fn stat_vault_entry(dir: &VaultDir, name: &OsStr) -> io::Result<libc::stat> {
    let name = CString::new(name.as_bytes())?;
    let mut stat = std::mem::MaybeUninit::<libc::stat>::uninit();
    // SAFETY: the descriptor is borrowed from `dir`, open for the whole call;
    // `name` is a NUL-terminated string that outlives the call; `stat` points
    // to writable memory of the size of `libc::stat`.
    let status = unsafe {
        libc::fstatat(dir.fd.as_raw_fd(), name.as_ptr(), stat.as_mut_ptr(), libc::AT_SYMLINK_NOFOLLOW)
    };
    if status != 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: fstatat returned 0, so it filled every field of `stat`.
    Ok(unsafe { stat.assume_init() })
}
