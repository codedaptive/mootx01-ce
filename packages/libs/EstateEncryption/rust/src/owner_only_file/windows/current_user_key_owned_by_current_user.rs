//! Whether a key under `HKEY_CURRENT_USER` is owned by the user the process
//! runs as (the token user) (S-570, S-590). The owner compare is
//! `handle_facts`'s, the one `restrict_current_user_key_to_owner` also makes
//! on its own opened key before it sets anything (S-591).
//!
//! The calls are hand-declared FFI (`ffi`, K-10), hence `unsafe`; each block
//! says why it is sound. Type-checked from a Mac (`make check-windows`),
//! never run here.

use super::super::current_user_key::registry_open_outcome;
use super::ffi::{Handle, Hkey, RegCloseKey, RegOpenKeyExW, HKEY_CURRENT_USER, READ_CONTROL};
use super::ffi_security::SE_REGISTRY_KEY;
use super::handle_facts::owner_is_current_user;
use std::io;
use std::iter::once;

/// `Some(true)` when `HKEY_CURRENT_USER\subkey`'s owner is the token user;
/// `Some(false)` when it is another SID or the key has no owner; `None` when
/// the key does not exist. The key is opened for `READ_CONTROL` only, never
/// created. A registry open failure other than a missing key is its status
/// as a raw OS error; a failure to read the token user or the key's owner
/// reads "owner-only access list: <call> failed: <os>" (kind `Other`, no raw
/// OS code).
///
/// Windows only.
pub fn current_user_key_owned_by_current_user(subkey: &str) -> io::Result<Option<bool>> {
    let wide: Vec<u16> = subkey.encode_utf16().chain(once(0)).collect();
    let mut key: Hkey = 0;
    // SAFETY: `wide` is NUL-terminated and outlives the call; `key` is a valid
    // out pointer the call writes the opened key to.
    let status = unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, wide.as_ptr(), 0, READ_CONTROL, &mut key) };
    if !registry_open_outcome(status)? {
        return Ok(None);
    }
    // An HKEY is a handle GetSecurityInfo reads as SE_REGISTRY_KEY.
    let owned = owner_is_current_user(key as Handle, SE_REGISTRY_KEY);
    // SAFETY: `key` is the key RegOpenKeyExW opened; it is closed once, here.
    // A failed close changes no answer, so its status is not read.
    unsafe { RegCloseKey(key) };
    owned.map(Some)
}
