//! `list_vault_dir`: the entries of an open vault folder with their types,
//! links not followed. On unix it holds the `unsafe` directory-stream calls
//! (`fdopendir`, `rewinddir`, `readdir`, `closedir`): std lists only by path.
//! One file: one symbol in a unix and a non-unix `cfg` arm, plus the private
//! `errno_location` (unix only, one arm per target OS group), which only the unix arm calls.

use crate::vault_component_kind::VaultComponentKind;
use crate::vault_dir::VaultDir;
use std::ffi::OsString;
use std::io;

/// Every entry of `dir` except `.` and `..`, with its type, links not
/// followed: `Some(Folder)` for a real folder, `Some(File)` for a regular
/// file, `None` for a link, anything else, or an entry whose type cannot be
/// read (on unix, one removed between the listing and its `fstatat`).
///
/// unix: the listing reads a duplicate of the folder's descriptor, so the
/// folder is listed even after it was renamed or replaced at its path; each
/// entry's type comes from `fstatat` under the same descriptor.
#[cfg(unix)]
pub(crate) fn list_vault_dir(dir: &VaultDir) -> io::Result<Vec<(OsString, Option<VaultComponentKind>)>> {
    use crate::stat_vault_entry::stat_vault_entry;
    use std::os::fd::{FromRawFd, IntoRawFd, OwnedFd};
    use std::os::unix::ffi::OsStrExt;

    let raw = dir.fd.try_clone()?.into_raw_fd();
    // SAFETY: `raw` is an open descriptor this function owns; on success the
    // stream takes it over and `closedir` below closes it.
    let stream = unsafe { libc::fdopendir(raw) };
    if stream.is_null() {
        let error = io::Error::last_os_error();
        // SAFETY: fdopendir failed, so `raw` is still owned here; this closes it.
        drop(unsafe { OwnedFd::from_raw_fd(raw) });
        return Err(error);
    }
    // The duplicate shares its read position with `dir`'s descriptor.
    // SAFETY: `stream` is the open stream made above.
    unsafe { libc::rewinddir(stream) };
    let mut entries = Vec::new();
    let result = loop {
        // SAFETY: errno is this thread's; cleared so a NULL from readdir can
        // be told apart: the end of the folder, or an error.
        unsafe { *errno_location() = 0 };
        // SAFETY: `stream` is open until the closedir below.
        let entry = unsafe { libc::readdir(stream) };
        if entry.is_null() {
            let error = io::Error::last_os_error();
            break if error.raw_os_error() == Some(0) { Ok(()) } else { Err(error) };
        }
        // SAFETY: readdir returned a valid entry whose `d_name` is a
        // NUL-terminated string, read before the next readdir call.
        let name = unsafe { std::ffi::CStr::from_ptr((*entry).d_name.as_ptr()) };
        let name = std::ffi::OsStr::from_bytes(name.to_bytes());
        if name == "." || name == ".." {
            continue;
        }
        // An entry gone between readdir and fstatat has no type: `None`.
        let kind = stat_vault_entry(dir, name).ok().and_then(|stat| match stat.st_mode & libc::S_IFMT {
            libc::S_IFDIR => Some(VaultComponentKind::Folder),
            libc::S_IFREG => Some(VaultComponentKind::File),
            _ => None,
        });
        entries.push((name.to_os_string(), kind));
    };
    // SAFETY: `stream` is open and closed exactly once, here; this also
    // closes the duplicate descriptor.
    unsafe { libc::closedir(stream) };
    result.map(|()| entries)
}

#[cfg(all(unix, any(target_os = "linux", target_os = "emscripten")))]
unsafe fn errno_location() -> *mut libc::c_int {
    libc::__errno_location()
}

#[cfg(all(unix, target_os = "android"))]
unsafe fn errno_location() -> *mut libc::c_int {
    libc::__errno()
}

#[cfg(all(unix, not(any(target_os = "linux", target_os = "emscripten", target_os = "android"))))]
unsafe fn errno_location() -> *mut libc::c_int {
    libc::__error()
}

/// Windows and other platforms list by path: on Windows the held folder
/// cannot be renamed or removed, so its path keeps naming it.
#[cfg(not(unix))]
pub(crate) fn list_vault_dir(dir: &VaultDir) -> io::Result<Vec<(OsString, Option<VaultComponentKind>)>> {
    std::fs::read_dir(&dir.path)?
        .map(|entry| {
            let entry = entry?;
            let file_type = entry.file_type()?;
            let kind = if file_type.is_dir() {
                Some(VaultComponentKind::Folder)
            } else if file_type.is_file() {
                Some(VaultComponentKind::File)
            } else {
                None
            };
            Ok((entry.file_name(), kind))
        })
        .collect()
}
