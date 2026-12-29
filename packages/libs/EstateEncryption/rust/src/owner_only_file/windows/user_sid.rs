//! The user this process runs as, as a binary SID and its string form, and the
//! owner-only security descriptor built from it.
//!
//! The calls are hand-declared FFI (`ffi`, K-10), hence `unsafe`; each block
//! says why it is sound.

use super::ffi::{
    ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW, GetCurrentProcess,
    GetTokenInformation, OpenProcessToken, SDDL_REVISION_1,
};
use super::helpers::{call_failed, failed, LocalBuffer};
use crate::owner_only_sddl;
use std::ffi::{c_void, OsStr};
use std::io;
use std::iter::once;
use std::os::windows::ffi::OsStrExt as _;
use std::os::windows::io::{AsRawHandle as _, FromRawHandle as _, OwnedHandle};
use std::ptr::null_mut;

const TOKEN_QUERY: u32 = 0x0008;
/// `TokenUser` in the `TOKEN_INFORMATION_CLASS` enum.
const TOKEN_USER: i32 = 1;
const ERROR_INSUFFICIENT_BUFFER: i32 = 122;

/// The process user's SID: the `TOKEN_USER` buffer that holds the binary SID,
/// kept so `sid()` stays valid, and the string form (`S-1-5-21-…`).
pub(super) struct UserSid {
    /// u64 cells: TOKEN_USER holds pointers, so the buffer must be pointer-aligned.
    buffer: Vec<u64>,
    pub(super) text: String,
}

impl UserSid {
    /// The binary SID, valid while `self` lives.
    pub(super) fn sid(&self) -> *mut c_void {
        // SAFETY: `buffer` (aligned for a pointer) holds the TOKEN_USER the
        // token query wrote, whose first field, `User.Sid`, points into it.
        unsafe { self.buffer.as_ptr().cast::<*mut c_void>().read() }
    }
}

/// The SID of the user this process runs as. A failure is `<call> failed: <os>`.
pub(super) fn user_sid() -> Result<UserSid, String> {
    let mut raw = null_mut();
    // SAFETY: GetCurrentProcess returns a pseudo handle that needs no close;
    // `raw` is a valid out pointer.
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut raw) } == 0 {
        return Err(call_failed("OpenProcessToken", io::Error::last_os_error()));
    }
    // SAFETY: `raw` is the token handle just opened; it is closed once, on drop.
    let token = unsafe { OwnedHandle::from_raw_handle(raw) };
    let mut length = 0_u32;
    // SAFETY: a null buffer of length 0 asks only for the size, which the call
    // reports by failing with ERROR_INSUFFICIENT_BUFFER.
    let ok = unsafe { GetTokenInformation(token.as_raw_handle(), TOKEN_USER, null_mut(), 0, &mut length) };
    let os = io::Error::last_os_error();
    if ok != 0 || os.raw_os_error() != Some(ERROR_INSUFFICIENT_BUFFER) {
        return Err(call_failed("GetTokenInformation", os));
    }
    let mut buffer = vec![0_u64; (length as usize).div_ceil(8)];
    // SAFETY: `buffer` has at least `length` writable bytes.
    let ok = unsafe {
        GetTokenInformation(token.as_raw_handle(), TOKEN_USER, buffer.as_mut_ptr().cast(), length, &mut length)
    };
    if ok == 0 {
        return Err(call_failed("GetTokenInformation", io::Error::last_os_error()));
    }
    let mut user = UserSid { buffer, text: String::new() };
    let mut text = null_mut();
    // SAFETY: `user.sid()` points into `user.buffer`, live for the call; `text`
    // is a valid out pointer.
    if unsafe { ConvertSidToStringSidW(user.sid(), &mut text) } == 0 {
        return Err(call_failed("ConvertSidToStringSidW", io::Error::last_os_error()));
    }
    let text = LocalBuffer(text.cast());
    let start = text.0.cast::<u16>().cast_const();
    // SAFETY: the call returned a NUL-terminated wide string, live until
    // `text` drops at the end of this function.
    let wide = unsafe {
        let length = (0..).take_while(|&i| *start.add(i) != 0).count();
        std::slice::from_raw_parts(start, length)
    };
    user.text = String::from_utf16_lossy(wide);
    Ok(user)
}

/// A self-relative security descriptor for the process user, from
/// `owner_only_sddl`: owner the user, and a protected (`P`: no inherited
/// entries) access list with one entry granting the user `rights` (`FA` for a
/// file or folder, `KA` for a registry key) with the entry flags `ace_flags`
/// (`OICI` for a folder, so its new children get the same entry) and no one
/// else anything.
pub(super) fn owner_only_descriptor(rights: &str, ace_flags: &str) -> io::Result<LocalBuffer> {
    let sid = user_sid().map_err(|e| io::Error::other(format!("owner-only access list: {e}")))?.text;
    let sddl: Vec<u16> =
        OsStr::new(&owner_only_sddl(&sid, rights, ace_flags)).encode_wide().chain(once(0)).collect();
    let mut descriptor = null_mut();
    // SAFETY: `sddl` is NUL-terminated and outlives the call; `descriptor` is
    // a valid out pointer; the size out pointer may be null.
    let ok = unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(sddl.as_ptr(), SDDL_REVISION_1, &mut descriptor, null_mut())
    };
    if ok == 0 {
        return Err(failed("ConvertStringSecurityDescriptorToSecurityDescriptorW", io::Error::last_os_error()));
    }
    Ok(LocalBuffer(descriptor))
}
