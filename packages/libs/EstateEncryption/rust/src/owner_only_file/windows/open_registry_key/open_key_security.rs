//! The restrict's three calls on its one opened key: the link check
//! (`RegQueryValueExW` of `SymbolicLinkValue`), the owner check
//! (`GetSecurityInfo`, `SE_REGISTRY_KEY`, through `handle_facts`) and the
//! owner-only set (`RegSetKeySecurity`).
//!
//! The calls are hand-declared FFI (`ffi`, `ffi_security`, K-10), hence
//! `unsafe`; each block says why it is sound.

use super::super::super::current_user_key::{registry_link_outcome, OpenKeySecurity};
use super::super::ffi::{Handle, RegQueryValueExW};
use super::super::ffi_security::{
    RegSetKeySecurity, DACL_SECURITY_INFORMATION, OWNER_SECURITY_INFORMATION, PROTECTED_DACL_SECURITY_INFORMATION,
    SE_REGISTRY_KEY,
};
use super::OpenRegistryKey;
use std::io;
use std::iter::once;
use std::ptr::null_mut;

impl OpenKeySecurity for OpenRegistryKey {
    /// A registry link keeps its target in a `REG_LINK` value named
    /// `SymbolicLinkValue`; only the type is read, no data.
    fn is_link(&self) -> io::Result<bool> {
        let name: Vec<u16> = "SymbolicLinkValue".encode_utf16().chain(once(0)).collect();
        let mut value_type = 0_u32;
        // SAFETY: `key` is open with KEY_QUERY_VALUE; `name` is NUL-terminated
        // and outlives the call; `value_type` is a valid out pointer; the
        // reserved, data and length pointers may be null.
        let status =
            unsafe { RegQueryValueExW(self.key, name.as_ptr(), null_mut(), &mut value_type, null_mut(), null_mut()) };
        registry_link_outcome(status, value_type)
    }

    /// The owner read on this key, which is open with `READ_CONTROL`.
    fn owner_is_current_user(&self) -> io::Result<bool> {
        // An HKEY is a handle GetSecurityInfo reads as SE_REGISTRY_KEY.
        super::super::handle_facts::owner_is_current_user(self.key as Handle, SE_REGISTRY_KEY)
    }

    /// The owner and the protected list, from the key's descriptor, in one
    /// call; a nonzero status is its raw OS error.
    fn set_owner_only(&self) -> io::Result<()> {
        let information = OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION | PROTECTED_DACL_SECURITY_INFORMATION;
        // SAFETY: `key` is open with WRITE_DAC and WRITE_OWNER; `descriptor`
        // is the live self-relative descriptor, only read by the call.
        let status = unsafe { RegSetKeySecurity(self.key, information, self.descriptor.0) };
        if status != 0 {
            return Err(io::Error::from_raw_os_error(status));
        }
        Ok(())
    }
}
