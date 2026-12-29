//! The helpers every owner-only call site shares: the freed-on-drop system
//! buffer, the error wording and the verbatim wide path.
//!
//! `LocalBuffer`'s drop calls hand-declared FFI (`ffi`, K-10), hence `unsafe`;
//! the block says why it is sound.

use super::super::long_path_form::long_path_form;
use super::ffi::LocalFree;
use std::ffi::c_void;
use std::io;
use std::os::windows::ffi::OsStrExt as _;
use std::path::Path;

/// Memory the system allocated for us with `LocalAlloc`, freed on drop.
pub(super) struct LocalBuffer(pub(super) *mut c_void);

impl Drop for LocalBuffer {
    fn drop(&mut self) {
        // SAFETY: the pointer came from a successful call that hands its
        // result to the caller to `LocalFree`, and is freed only here.
        unsafe {
            LocalFree(self.0);
        }
    }
}

/// `<call> failed: <os>`, the part of every call failure's text that names it.
pub(super) fn call_failed(call: &str, os: io::Error) -> String {
    format!("{call} failed: {os}")
}

/// A call failure on the way to an owner-only file or folder.
pub(super) fn failed(call: &str, os: io::Error) -> io::Error {
    io::Error::other(format!("owner-only access list: {}", call_failed(call, os)))
}

/// `path`, absolute, as a NUL-terminated wide path in the form
/// `long_path_form` gives (`\\?\C:\…`, `\\?\UNC\server\share\…`), which the
/// calls take past MAX_PATH as std's own opens do.
pub(super) fn verbatim(path: &Path) -> Vec<u16> {
    let mut wide = long_path_form(&path.as_os_str().encode_wide().collect::<Vec<u16>>());
    wide.push(0);
    wide
}
