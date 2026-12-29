//! The owner-only folder create: the access list is given at creation.
//!
//! The calls are hand-declared FFI (`ffi`, K-10), hence `unsafe`; each block
//! says why it is sound.

use super::ffi::{CreateDirectoryW, SecurityAttributes, SECURITY_ATTRIBUTES_SIZE};
use super::helpers::{failed, verbatim};
use super::user_sid::owner_only_descriptor;
use super::volume::require_folder_keeps_acls;
use std::io;
use std::path::Path;

/// Create `path` as a new folder whose access list, given at creation, names
/// only the user this process runs as, with inheritance from its parent off;
/// the entry is inherited by the files and folders made in it (`OICI`). The
/// parent's volume is checked first, so nothing is created where the list
/// would be dropped. `CreateDirectoryW` fails on any entry already at the name
/// and never follows one. Its own error and the parent open's are returned
/// unprefixed, as the file create's are; every other failure names its call,
/// and the volume refusal names the volume.
pub(crate) fn create_dir_with_owner_only_list(path: &Path) -> io::Result<()> {
    let absolute = std::path::absolute(path).map_err(|e| failed("path::absolute", e))?;
    let parent = absolute.parent().unwrap_or(&absolute);
    require_folder_keeps_acls(&verbatim(parent))?;
    let descriptor = owner_only_descriptor("FA", "OICI")?;
    let attributes = SecurityAttributes {
        length: SECURITY_ATTRIBUTES_SIZE,
        security_descriptor: descriptor.0,
        inherit_handle: 0,
    };
    let name = verbatim(&absolute);
    // SAFETY: `name` is NUL-terminated and `attributes` (with the descriptor
    // `descriptor` keeps alive) outlives the call.
    if unsafe { CreateDirectoryW(name.as_ptr(), &attributes) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}
