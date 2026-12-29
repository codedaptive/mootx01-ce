//! The raw owner-only file create: the access list is given at creation.
//!
//! The calls are hand-declared FFI (`ffi`, K-10), hence `unsafe`; each block
//! says why it is sound.

use super::ffi::{
    CreateFileW, SecurityAttributes, CREATE_NEW, FILE_ATTRIBUTE_NORMAL, FILE_FLAG_OPEN_REPARSE_POINT,
    FILE_READ_ATTRIBUTES, GENERIC_WRITE, INVALID_HANDLE_VALUE, SECURITY_ATTRIBUTES_SIZE, SHARE_ALL,
};
use super::helpers::{failed, verbatim};
use super::user_sid::owner_only_descriptor;
use super::volume::require_folder_keeps_acls;
use std::fs::File;
use std::io;
use std::os::windows::io::{FromRawHandle as _, OwnedHandle};
use std::path::Path;
use std::ptr::null_mut;

/// Create `path` as a new file (`CREATE_NEW`, never following a reparse point
/// at the name) whose access list, given at creation, names only the user this
/// process runs as, with inheritance from the folder off. The folder's volume
/// is checked first, so nothing is created where the list would be dropped;
/// the file's own volume is the caller's pin (`pin_owner_only`). The create's
/// own error and the folder open's are returned unprefixed, so an existing
/// name is still `AlreadyExists` to the caller's retry and a missing folder
/// keeps its OS code; every other failure names its call, and the volume
/// refusal names the volume.
pub(crate) fn create_file_with_owner_only_list(path: &Path) -> io::Result<File> {
    let absolute = std::path::absolute(path).map_err(|e| failed("path::absolute", e))?;
    let folder = absolute.parent().unwrap_or(&absolute);
    require_folder_keeps_acls(&verbatim(folder))?;
    let descriptor = owner_only_descriptor("FA", "")?;
    let attributes = SecurityAttributes {
        length: SECURITY_ATTRIBUTES_SIZE,
        security_descriptor: descriptor.0,
        inherit_handle: 0,
    };
    let name = verbatim(&absolute);
    // SAFETY: `name` is NUL-terminated and `attributes` (with the descriptor
    // `descriptor` keeps alive) outlives the call; the template is null.
    let handle = unsafe {
        CreateFileW(
            name.as_ptr(),
            // FILE_READ_ATTRIBUTES too, so the pin step's volume query runs on a
            // handle that can read attributes.
            GENERIC_WRITE | FILE_READ_ATTRIBUTES,
            SHARE_ALL,
            &attributes,
            CREATE_NEW,
            FILE_ATTRIBUTE_NORMAL | FILE_FLAG_OPEN_REPARSE_POINT,
            null_mut(),
        )
    };
    if handle == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: `handle` is a file handle CreateFileW just opened; the `File`
    // owns it from here and closes it once.
    Ok(File::from(unsafe { OwnedHandle::from_raw_handle(handle) }))
}
