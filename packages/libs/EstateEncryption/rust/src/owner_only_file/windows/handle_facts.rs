//! What an open handle says about its entry, read on that handle alone so no
//! path is looked up again: its attributes and hard-link count, the path it
//! reports, whether the process user owns it (also read for a registry key),
//! and its volume's flags. Each fact is also readable on its own (the
//! attributes and link count together, from one call), for the denied open's
//! read-only handle, which may lack `READ_CONTROL`. The kernel32 calls only this file uses are declared here.
//!
//! The calls are hand-declared FFI (K-10), hence `unsafe`; each block says why
//! it is sound.

use super::ffi::{Bool, EqualSid, Handle};
use super::ffi_security::{GetSecurityInfo, OWNER_SECURITY_INFORMATION, SE_FILE_OBJECT};
use super::helpers::{failed, LocalBuffer};
use super::user_sid::user_sid;
use super::volume::volume_flags;
use std::io;
use std::ptr::null_mut;

/// `FILE_NAME_NORMALIZED | VOLUME_NAME_DOS`: the `\\?\C:\…` form `long_path_form` gives.
const FINAL_PATH_NORMALIZED_DOS: u32 = 0;
/// The first buffer for the final path, in UTF-16 units (MAX_PATH).
const FIRST_PATH_UNITS: usize = 260;

/// Win32 `BY_HANDLE_FILE_INFORMATION`: 13 DWORDs, 52 bytes. Only
/// `attributes` and `number_of_links` are read; the call writes the whole
/// struct. The three FILETIMEs (creation, last access, last write) are kept
/// as two plain cells each.
#[repr(C)]
#[allow(dead_code)]
#[derive(Default)]
struct ByHandleFileInformation {
    attributes: u32,
    times: [u32; 6],
    volume_serial_number: u32,
    file_size_high: u32,
    file_size_low: u32,
    number_of_links: u32,
    file_index_high: u32,
    file_index_low: u32,
}

#[link(name = "kernel32")]
extern "system" {
    fn GetFileInformationByHandle(file: Handle, information: *mut ByHandleFileInformation) -> Bool;
    fn GetFinalPathNameByHandleW(file: Handle, path: *mut u16, path_units: u32, flags: u32) -> u32;
}

/// The facts `check_target_facts` decides on, as read from one handle.
pub(super) struct HandleFacts {
    pub(super) attributes: u32,
    pub(super) number_of_links: u32,
    /// UTF-16, no trailing NUL.
    pub(super) final_path: Vec<u16>,
    pub(super) owner_is_current_user: bool,
    pub(super) volume_flags: u32,
}

impl HandleFacts {
    /// Read every fact from `handle`, which must be open with `READ_CONTROL`
    /// and `FILE_READ_ATTRIBUTES`. A failure reads "owner-only access list:
    /// <call> failed: <os>".
    pub(super) fn read(handle: Handle) -> io::Result<HandleFacts> {
        let (attributes, number_of_links) = file_information(handle)?;
        Ok(HandleFacts {
            attributes,
            number_of_links,
            final_path: final_path(handle)?,
            owner_is_current_user: owner_is_current_user(handle, SE_FILE_OBJECT)?,
            volume_flags: volume_flags(handle)?,
        })
    }
}

/// The entry's file attributes and hard-link count, in that order, read on
/// `handle` (`FILE_READ_ATTRIBUTES`) by one call, so both describe the same
/// object.
pub(super) fn file_information(handle: Handle) -> io::Result<(u32, u32)> {
    let mut information = ByHandleFileInformation::default();
    // SAFETY: `handle` is open for the call; `information` is a writable,
    // `repr(C)` BY_HANDLE_FILE_INFORMATION of the full 52 bytes.
    if unsafe { GetFileInformationByHandle(handle, &mut information) } == 0 {
        return Err(failed("GetFileInformationByHandle", io::Error::last_os_error()));
    }
    Ok((information.attributes, information.number_of_links))
}

/// The path the handle reports. The call returns the units written (no NUL)
/// when the buffer is big enough, otherwise the size it needs, so a result at
/// or above the buffer's length is retried with that size.
pub(super) fn final_path(handle: Handle) -> io::Result<Vec<u16>> {
    let mut path = vec![0_u16; FIRST_PATH_UNITS];
    loop {
        // The buffer is sized from a u32 the call returned, or from MAX_PATH.
        let units = path.len() as u32;
        // SAFETY: `handle` is open; `path` has `units` writable units.
        let written = unsafe { GetFinalPathNameByHandleW(handle, path.as_mut_ptr(), units, FINAL_PATH_NORMALIZED_DOS) };
        if written == 0 {
            return Err(failed("GetFinalPathNameByHandleW", io::Error::last_os_error()));
        }
        if written < units {
            path.truncate(written as usize);
            return Ok(path);
        }
        path.resize(written as usize, 0);
    }
}

/// Whether the owner of an entry or registry key is the process user, read
/// on `handle`, which must be open with `READ_CONTROL`; `object_type` is its
/// `SE_OBJECT_TYPE` (`SE_FILE_OBJECT` or `SE_REGISTRY_KEY`). A null owner is
/// not; FAT and exFAT keep none, but the volume check comes before the owner,
/// so it never decides there.
pub(super) fn owner_is_current_user(handle: Handle, object_type: i32) -> io::Result<bool> {
    let user = user_sid().map_err(|e| io::Error::other(format!("owner-only access list: {e}")))?;
    let mut owner = null_mut();
    let mut descriptor = null_mut();
    // SAFETY: `handle` is open with READ_CONTROL and is of `object_type`; the
    // group, list and SACL out pointers may be null; `owner` and `descriptor`
    // are valid out pointers.
    let code = unsafe {
        GetSecurityInfo(
            handle,
            object_type,
            OWNER_SECURITY_INFORMATION,
            &mut owner,
            null_mut(),
            null_mut(),
            null_mut(),
            &mut descriptor,
        )
    };
    if code != 0 {
        // The call returns its Win32 error code; codes fit in an i32.
        return Err(failed("GetSecurityInfo", io::Error::from_raw_os_error(code as i32)));
    }
    // `owner` points into this descriptor, so it lives until the compare.
    let _descriptor = LocalBuffer(descriptor);
    // SAFETY: `owner` points into the live descriptor; `user.sid()` is live
    // while `user` is.
    Ok(!owner.is_null() && unsafe { EqualSid(owner, user.sid()) } != 0)
}
