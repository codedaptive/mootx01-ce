//! The Win32 types, constants and calls the owner-only forms use, declared by
//! hand because the crate takes no Windows bindings crate (K-10): files,
//! folders, the process token, the access rights, and opening a key under
//! `HKEY_CURRENT_USER`, reading a value and closing the key. The helpers every call site shares are in
//! `helpers`; the security-information calls (`GetSecurityInfo`,
//! `SetSecurityInfo`, `RegSetKeySecurity` and the descriptor readers) are in
//! `ffi_security`.
//!
//! The calls are hand-declared FFI (K-10), hence `unsafe` to call; each call
//! site's block says why it is sound.

use std::ffi::c_void;
use std::os::windows::io::RawHandle;

/// Win32 `HANDLE`, the same pointer type as std's `RawHandle`.
pub(super) type Handle = RawHandle;
/// Win32 `BOOL`: zero is failure.
pub(super) type Bool = i32;
/// Win32 `HKEY`, a pointer-sized handle.
pub(super) type Hkey = isize;

/// `(HKEY)(ULONG_PTR)(LONG)0x80000001`: SIGN-extended to pointer width
/// (0xFFFF_FFFF_8000_0001 on 64-bit Windows); zero-extended it names no hive.
pub(super) const HKEY_CURRENT_USER: Hkey = 0x8000_0001_u32 as i32 as isize;
pub(super) const INVALID_HANDLE_VALUE: Handle = -1_isize as Handle;
/// Reading the owner. An owner holds it, and `WRITE_DAC`, by default.
pub(super) const READ_CONTROL: u32 = 0x0002_0000;
/// Setting the access list.
pub(super) const WRITE_DAC: u32 = 0x0004_0000;
/// Setting the owner.
pub(super) const WRITE_OWNER: u32 = 0x0008_0000;
/// Reading a key's values (its `SymbolicLinkValue`).
pub(super) const KEY_QUERY_VALUE: u32 = 0x0001;
/// Open the named key itself, not the key a registry link names.
pub(super) const REG_OPTION_OPEN_LINK: u32 = 0x0008;
pub(super) const FILE_READ_ATTRIBUTES: u32 = 0x0000_0080;
pub(super) const GENERIC_WRITE: u32 = 0x4000_0000;
/// `FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE`, the sharing std's
/// own opens use, so the temp can be linked and unlinked while open.
pub(super) const SHARE_ALL: u32 = 0x0000_0007;
pub(super) const CREATE_NEW: u32 = 1;
pub(super) const OPEN_EXISTING: u32 = 3;
pub(super) const FILE_ATTRIBUTE_NORMAL: u32 = 0x0000_0080;
pub(super) const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
/// Needed to open a directory handle at all.
pub(super) const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
pub(super) const SDDL_REVISION_1: u32 = 1;

/// Win32 `SECURITY_ATTRIBUTES`.
#[repr(C)]
pub(super) struct SecurityAttributes {
    pub(super) length: u32,
    pub(super) security_descriptor: *mut c_void,
    pub(super) inherit_handle: Bool,
}

pub(super) const SECURITY_ATTRIBUTES_SIZE: u32 = std::mem::size_of::<SecurityAttributes>() as u32;

#[link(name = "kernel32")]
extern "system" {
    pub(super) fn CreateFileW(
        file_name: *const u16,
        desired_access: u32,
        share_mode: u32,
        security_attributes: *const SecurityAttributes,
        creation_disposition: u32,
        flags_and_attributes: u32,
        template_file: Handle,
    ) -> Handle;
    pub(super) fn CreateDirectoryW(path_name: *const u16, security_attributes: *const SecurityAttributes) -> Bool;
    pub(super) fn GetVolumeInformationByHandleW(
        file: Handle,
        volume_name: *mut u16,
        volume_name_size: u32,
        volume_serial_number: *mut u32,
        maximum_component_length: *mut u32,
        file_system_flags: *mut u32,
        file_system_name: *mut u16,
        file_system_name_size: u32,
    ) -> Bool;
    pub(super) fn GetCurrentProcess() -> Handle;
    pub(super) fn LocalFree(memory: *mut c_void) -> *mut c_void;
}

#[link(name = "advapi32")]
extern "system" {
    pub(super) fn OpenProcessToken(process: Handle, desired_access: u32, token: *mut Handle) -> Bool;
    pub(super) fn GetTokenInformation(
        token: Handle,
        information_class: i32,
        information: *mut c_void,
        information_length: u32,
        return_length: *mut u32,
    ) -> Bool;
    pub(super) fn ConvertSidToStringSidW(sid: *mut c_void, string_sid: *mut *mut u16) -> Bool;
    pub(super) fn ConvertStringSecurityDescriptorToSecurityDescriptorW(
        string_security_descriptor: *const u16,
        string_sd_revision: u32,
        security_descriptor: *mut *mut c_void,
        security_descriptor_size: *mut u32,
    ) -> Bool;
    /// Returns a Win32 error code (0 is success), not a `BOOL`, and does not
    /// set the thread's last error.
    pub(super) fn GetNamedSecurityInfoW(
        object_name: *const u16,
        object_type: i32,
        security_info: u32,
        owner: *mut *mut c_void,
        group: *mut *mut c_void,
        dacl: *mut *mut c_void,
        sacl: *mut *mut c_void,
        security_descriptor: *mut *mut c_void,
    ) -> u32;
    pub(super) fn GetSecurityDescriptorControl(
        security_descriptor: *mut c_void,
        control: *mut u16,
        revision: *mut u32,
    ) -> Bool;
    pub(super) fn GetAclInformation(
        acl: *mut c_void,
        information: *mut c_void,
        information_length: u32,
        information_class: i32,
    ) -> Bool;
    pub(super) fn GetAce(acl: *mut c_void, index: u32, ace: *mut *mut c_void) -> Bool;
    pub(super) fn EqualSid(sid1: *mut c_void, sid2: *mut c_void) -> Bool;
    /// Returns a Win32 error code (0 is success), not a `BOOL`.
    pub(super) fn RegOpenKeyExW(
        hkey: Hkey,
        sub_key: *const u16,
        options: u32,
        sam_desired: u32,
        result: *mut Hkey,
    ) -> i32;
    /// Returns a Win32 error code (0 is success), not a `BOOL`. The signature
    /// matches `windows_ffi.rs`'s own declaration.
    pub(super) fn RegQueryValueExW(
        hkey: Hkey,
        value_name: *const u16,
        reserved: *mut u32,
        value_type: *mut u32,
        data: *mut u8,
        data_len: *mut u32,
    ) -> i32;
    /// Returns a Win32 error code (0 is success), not a `BOOL`.
    pub(super) fn RegCloseKey(hkey: Hkey) -> i32;
}
