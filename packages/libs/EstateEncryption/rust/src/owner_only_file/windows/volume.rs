//! The volume check: a list given at creation, or written onto an existing
//! entry, on a volume that keeps no access lists (FAT, exFAT) is silently
//! dropped, so every owner-only form confirms the volume first. The decision
//! on the flags is `require_persistent_acls_flag`; this file opens and queries.
//!
//! The calls are hand-declared FFI (`ffi`, K-10), hence `unsafe`; each block
//! says why it is sound.

use super::super::require_persistent_acls_flag::require_persistent_acls_flag;
use super::ffi::{
    CreateFileW, GetVolumeInformationByHandleW, Handle, FILE_FLAG_BACKUP_SEMANTICS, FILE_READ_ATTRIBUTES,
    INVALID_HANDLE_VALUE, OPEN_EXISTING, SHARE_ALL,
};
use super::helpers::failed;
use std::io;
use std::os::windows::io::{AsRawHandle as _, FromRawHandle as _, OwnedHandle};
use std::ptr::{null, null_mut};

/// Fail unless the volume holding `handle`'s file or folder keeps access lists.
pub(crate) fn require_persistent_acls(handle: Handle) -> io::Result<()> {
    require_persistent_acls_flag(volume_flags(handle)?)
}

/// Fail unless the volume holding the existing folder `folder` (a
/// NUL-terminated verbatim wide path) keeps access lists, so nothing is
/// created in it where the list would be dropped. A folder that cannot be
/// opened fails with the OS error as is, its code intact.
pub(super) fn require_folder_keeps_acls(folder: &[u16]) -> io::Result<()> {
    let folder = open_existing(folder)?;
    require_persistent_acls(folder.as_raw_handle())
}

/// The file-system flags of the volume holding `handle`'s file or folder.
pub(super) fn volume_flags(handle: Handle) -> io::Result<u32> {
    let mut flags = 0_u32;
    // SAFETY: `handle` is open for the call; the name buffers are null with
    // size 0, which the call allows; `flags` is a valid out pointer.
    let ok = unsafe {
        GetVolumeInformationByHandleW(handle, null_mut(), 0, null_mut(), null_mut(), &mut flags, null_mut(), 0)
    };
    if ok == 0 {
        return Err(failed("GetVolumeInformationByHandleW", io::Error::last_os_error()));
    }
    Ok(flags)
}

/// Open the existing file or folder `name` (a NUL-terminated wide path) for
/// its attributes only, following a link. A failure is the OS error as is, so
/// its code reaches the caller (`ERROR_FILE_NOT_FOUND` for a missing folder,
/// `ERROR_PATH_NOT_FOUND` when a folder above it is missing).
fn open_existing(name: &[u16]) -> io::Result<OwnedHandle> {
    // SAFETY: `name` is NUL-terminated and outlives the call; no security
    // attributes and no template.
    let handle = unsafe {
        CreateFileW(
            name.as_ptr(),
            FILE_READ_ATTRIBUTES,
            SHARE_ALL,
            null(),
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS,
            null_mut(),
        )
    };
    if handle == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: `handle` was just opened and is closed once, when this drops.
    Ok(unsafe { OwnedHandle::from_raw_handle(handle) })
}
