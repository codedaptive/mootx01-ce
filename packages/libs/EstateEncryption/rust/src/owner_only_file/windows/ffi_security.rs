//! The advapi32 security-information calls and constants the existing-entry
//! forms share: reading a file's, folder's or registry key's owner, setting
//! an entry's access list or a key's owner and access list, and taking the
//! list out of a descriptor. Declared by hand because the crate takes no
//! Windows bindings crate (K-10); the other declarations are in `ffi`.
//!
//! The calls are hand-declared FFI, hence `unsafe` to call; each call site's
//! block says why it is sound.

use super::ffi::{Bool, Handle, Hkey};
use std::ffi::c_void;

/// `SE_FILE_OBJECT` in the `SE_OBJECT_TYPE` enum.
pub(super) const SE_FILE_OBJECT: i32 = 1;
/// `SE_REGISTRY_KEY` in the `SE_OBJECT_TYPE` enum.
pub(super) const SE_REGISTRY_KEY: i32 = 4;
pub(super) const OWNER_SECURITY_INFORMATION: u32 = 0x0000_0001;
pub(super) const DACL_SECURITY_INFORMATION: u32 = 0x0000_0004;
/// Set with a list: the list takes no entries from its parent.
pub(super) const PROTECTED_DACL_SECURITY_INFORMATION: u32 = 0x8000_0000;
/// The descriptor's access list takes no entries from its parent.
pub(super) const SE_DACL_PROTECTED: u16 = 0x1000;

#[link(name = "advapi32")]
extern "system" {
    /// Returns a Win32 error code (0 is success), not a `BOOL`, and does not
    /// set the thread's last error. The descriptor it returns is the caller's
    /// to `LocalFree`.
    pub(super) fn GetSecurityInfo(
        handle: Handle,
        object_type: i32,
        security_info: u32,
        owner: *mut *mut c_void,
        group: *mut *mut c_void,
        dacl: *mut *mut c_void,
        sacl: *mut *mut c_void,
        security_descriptor: *mut *mut c_void,
    ) -> u32;
    /// Returns a Win32 error code (0 is success), not a `BOOL`.
    pub(super) fn SetSecurityInfo(
        handle: Handle,
        object_type: i32,
        security_info: u32,
        owner: *mut c_void,
        group: *mut c_void,
        dacl: *mut c_void,
        sacl: *mut c_void,
    ) -> u32;
    pub(super) fn GetSecurityDescriptorDacl(
        security_descriptor: *mut c_void,
        dacl_present: *mut Bool,
        dacl: *mut *mut c_void,
        dacl_defaulted: *mut Bool,
    ) -> Bool;
    /// Returns a Win32 error code (0 is success), not a `BOOL`.
    pub(super) fn RegSetKeySecurity(hkey: Hkey, security_information: u32, descriptor: *mut c_void) -> i32;
}
