//! The owner-only check on an existing folder's access list.
//!
//! The calls are hand-declared FFI (`ffi`, K-10), hence `unsafe`; each block
//! says why it is sound.

use super::ffi::{EqualSid, GetAce, GetAclInformation, GetNamedSecurityInfoW, GetSecurityDescriptorControl};
use super::ffi_security::{DACL_SECURITY_INFORMATION, SE_DACL_PROTECTED, SE_FILE_OBJECT};
use super::helpers::{call_failed, verbatim, LocalBuffer};
use super::user_sid::{user_sid, UserSid};
use std::ffi::c_void;
use std::io;
use std::path::Path;
use std::ptr::null_mut;

/// `AclSizeInformation` in the `ACL_INFORMATION_CLASS` enum.
const ACL_SIZE_INFORMATION: i32 = 2;
const ACCESS_ALLOWED_ACE_TYPE: u8 = 0;
const ACCESS_DENIED_ACE_TYPE: u8 = 1;
/// Where `SidStart` sits in an `ACCESS_ALLOWED_ACE`: after the 4-byte
/// `ACE_HEADER` and the 4-byte access mask.
const ALLOWED_ACE_SID_OFFSET: usize = 8;

/// Win32 `ACL_SIZE_INFORMATION`. Only `ace_count` is read; the other fields
/// are there because the call writes the whole struct.
#[repr(C)]
#[allow(dead_code)]
struct AclSizeInformation {
    ace_count: u32,
    acl_bytes_in_use: u32,
    acl_bytes_free: u32,
}

/// Win32 `ACE_HEADER`. Only `ace_type` is read; the layout needs the rest.
#[repr(C)]
#[allow(dead_code)]
struct AceHeader {
    ace_type: u8,
    ace_flags: u8,
    ace_size: u16,
}

/// Whether the folder `path` has an access list only this process's user can
/// pass: the list is protected (no entries inherited from the parent), is not
/// a null list, and every entry either denies access or allows it to the user
/// alone. `Err` is `<call> failed: <os>` for a call that could not run.
pub(crate) fn dir_is_owner_only(path: &Path) -> Result<bool, String> {
    let user = user_sid()?;
    let absolute = std::path::absolute(path).map_err(|e| call_failed("path::absolute", e))?;
    let name = verbatim(&absolute);
    let mut dacl = null_mut();
    let mut descriptor = null_mut();
    // SAFETY: `name` is NUL-terminated and outlives the call; the owner, group
    // and SACL out pointers may be null; `dacl` and `descriptor` are valid out
    // pointers.
    let code = unsafe {
        GetNamedSecurityInfoW(
            name.as_ptr(),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION,
            null_mut(),
            null_mut(),
            &mut dacl,
            null_mut(),
            &mut descriptor,
        )
    };
    if code != 0 {
        // The call returns its Win32 error code; codes fit in an i32.
        return Err(call_failed("GetNamedSecurityInfoW", io::Error::from_raw_os_error(code as i32)));
    }
    // `dacl` points into this descriptor, so it lives until the walk is done.
    let descriptor = LocalBuffer(descriptor);
    let mut control = 0_u16;
    let mut revision = 0_u32;
    // SAFETY: `descriptor` is the live descriptor the call returned; both out
    // pointers are valid.
    if unsafe { GetSecurityDescriptorControl(descriptor.0, &mut control, &mut revision) } == 0 {
        return Err(call_failed("GetSecurityDescriptorControl", io::Error::last_os_error()));
    }
    // A null list grants everyone everything.
    if control & SE_DACL_PROTECTED == 0 || dacl.is_null() {
        return Ok(false);
    }
    acl_names_only(dacl, &user)
}

/// Whether every entry of the access list `dacl` either denies access or
/// allows it to `user` alone. `dacl` must stay live for the call.
fn acl_names_only(dacl: *mut c_void, user: &UserSid) -> Result<bool, String> {
    let mut size = AclSizeInformation { ace_count: 0, acl_bytes_in_use: 0, acl_bytes_free: 0 };
    // SAFETY: `dacl` is a live list (this function's contract); `size` is a
    // writable ACL_SIZE_INFORMATION of the length passed.
    let ok = unsafe {
        GetAclInformation(
            dacl,
            (&mut size as *mut AclSizeInformation).cast(),
            std::mem::size_of::<AclSizeInformation>() as u32,
            ACL_SIZE_INFORMATION,
        )
    };
    if ok == 0 {
        return Err(call_failed("GetAclInformation", io::Error::last_os_error()));
    }
    for index in 0..size.ace_count {
        let mut ace = null_mut();
        // SAFETY: `dacl` is live, `index` is below its entry count, and `ace`
        // is a valid out pointer.
        if unsafe { GetAce(dacl, index, &mut ace) } == 0 {
            return Err(call_failed("GetAce", io::Error::last_os_error()));
        }
        // SAFETY: `ace` points at an entry inside the live list, which starts
        // with an ACE_HEADER; read unaligned so no alignment is assumed.
        let header = unsafe { ace.cast::<AceHeader>().read_unaligned() };
        match header.ace_type {
            ACCESS_DENIED_ACE_TYPE => {}
            // SAFETY: an ACCESS_ALLOWED_ACE holds its SID at this offset,
            // inside the live list; `user.sid()` is live while `user` is.
            ACCESS_ALLOWED_ACE_TYPE
                if unsafe { EqualSid(ace.cast::<u8>().add(ALLOWED_ACE_SID_OFFSET).cast(), user.sid()) } != 0 => {}
            _ => return Ok(false),
        }
    }
    Ok(true)
}
