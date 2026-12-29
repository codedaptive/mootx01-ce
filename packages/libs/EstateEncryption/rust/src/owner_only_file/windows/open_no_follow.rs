//! The one open of an existing entry that `OwnerOnlyTarget::open` checks and
//! `restrict` writes through: no-follow, with the rights both phases need.
//! A denied open is classified by a second, read-only open of the same path,
//! which reads what it can and applies the same checks in the same order.
//!
//! The call is hand-declared FFI (`ffi`, K-10), hence `unsafe`; each block
//! says why it is sound.

use super::super::denied_facts::DeniedFacts;
use super::super::denied_open_error::denied_open_error;
use super::super::long_path_form::long_path_form;
use super::super::open_error::open_error;
use super::ffi::{
    CreateFileW, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_READ_ATTRIBUTES, INVALID_HANDLE_VALUE,
    OPEN_EXISTING, READ_CONTROL, SHARE_ALL, WRITE_DAC,
};
use super::ffi_security::SE_FILE_OBJECT;
use super::handle_facts::{file_information, final_path, owner_is_current_user};
use super::helpers::{call_failed, verbatim};
use super::volume::volume_flags;
use crate::OwnerOnlyTargetError;
use std::io;
use std::os::windows::ffi::OsStrExt as _;
use std::os::windows::io::{AsRawHandle as _, FromRawHandle as _, OwnedHandle};
use std::path::Path;
use std::ptr::{null, null_mut};

/// `ERROR_ACCESS_DENIED`.
const ERROR_ACCESS_DENIED: i32 = 5;

/// Open the entry at the absolute `path` (by its `verbatim` name) itself,
/// never a link's target (`FILE_FLAG_OPEN_REPARSE_POINT`;
/// `FILE_FLAG_BACKUP_SEMANTICS` opens a folder too). A missing entry is
/// `Missing`. A denied open is classified by `classify_denied`. Any other
/// failure is `Io`, keeping its kind.
pub(super) fn open_no_follow(path: &Path) -> Result<OwnedHandle, OwnerOnlyTargetError> {
    let name = verbatim(path);
    // `READ_CONTROL` reads the owner (`GetSecurityInfo`) and `WRITE_DAC` sets
    // the access list (`SetSecurityInfo`); `restrict` writes no owner. An owner
    // holds both by default; an OWNER RIGHTS entry that denies them still
    // refuses the open.
    open_existing(&name, READ_CONTROL | WRITE_DAC | FILE_READ_ATTRIBUTES).map_err(|os| {
        match open_error(os) {
            OwnerOnlyTargetError::Io(os) => {
                let denied = os.raw_os_error() == Some(ERROR_ACCESS_DENIED);
                let worded = io::Error::new(os.kind(), format!("owner-only access list: {}", call_failed("CreateFileW", os)));
                if denied {
                    classify_denied(path, &name, worded)
                } else {
                    OwnerOnlyTargetError::Io(worded)
                }
            }
            missing => missing,
        }
    })
}

/// The refusal for the entry at `path`, opened as `name`, whose open was
/// denied with `denied`. A second, no-follow open of `name` with
/// `READ_CONTROL | FILE_READ_ATTRIBUTES` (`FILE_READ_ATTRIBUTES` alone, owner
/// unknown, if that is denied too) reads the attributes and the hard-link
/// count (one call), the final path, the volume flags and the owner; nothing
/// is written, and the handle is closed on return. The final path is
/// compared with `path` in the form `long_path_form` gives.
/// `denied_open_error` then applies the open's checks in the open's order:
/// `Redirected` (a reparse point, another final path, more than one hard
/// link), `NoAccessLists`, `NotOwnedByCurrentUser`, otherwise `Io`
/// (`denied`). Unread attributes and link count, or an unread final path,
/// leave only `Io` (`denied`). An
/// entry gone by the second open is `Missing`; any other failure of that open
/// is `Io` (`denied`).
fn classify_denied(path: &Path, name: &[u16], denied: io::Error) -> OwnerOnlyTargetError {
    let (opened, owner_readable) = match open_read_only(name) {
        Ok(opened) => opened,
        Err(os) => {
            return match open_error(os) {
                OwnerOnlyTargetError::Io(_) => OwnerOnlyTargetError::Io(denied),
                missing => missing,
            }
        }
    };
    let handle = opened.as_raw_handle();
    let (Ok((attributes, number_of_links)), Ok(final_path)) = (file_information(handle), final_path(handle)) else {
        return denied_open_error(None, denied);
    };
    let facts = DeniedFacts {
        attributes,
        number_of_links,
        named_path: &long_path_form(&path.as_os_str().encode_wide().collect::<Vec<u16>>()),
        final_path: &final_path,
        volume_flags: volume_flags(handle).ok(),
        owner_is_current_user: if owner_readable { owner_is_current_user(handle, SE_FILE_OBJECT).ok() } else { None },
    };
    denied_open_error(Some(&facts), denied)
}

/// The read-only open of `name`, and whether it has `READ_CONTROL` to read
/// the owner: `READ_CONTROL | FILE_READ_ATTRIBUTES`, or, if that is denied,
/// `FILE_READ_ATTRIBUTES` alone.
fn open_read_only(name: &[u16]) -> io::Result<(OwnedHandle, bool)> {
    match open_existing(name, READ_CONTROL | FILE_READ_ATTRIBUTES) {
        Err(os) if os.raw_os_error() == Some(ERROR_ACCESS_DENIED) => Ok((open_existing(name, FILE_READ_ATTRIBUTES)?, false)),
        opened => opened.map(|handle| (handle, true)),
    }
}

/// `CreateFileW` of the existing entry `name` with `access`, no-follow, the
/// OS error unchanged on failure.
fn open_existing(name: &[u16], access: u32) -> io::Result<OwnedHandle> {
    // SAFETY: `name` is NUL-terminated and outlives the call; no security
    // attributes and no template.
    let handle = unsafe {
        CreateFileW(
            name.as_ptr(),
            access,
            SHARE_ALL,
            null(),
            OPEN_EXISTING,
            FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS,
            null_mut(),
        )
    };
    if handle == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: `handle` was just opened and is closed once, when this drops.
    Ok(unsafe { OwnedHandle::from_raw_handle(handle) })
}
