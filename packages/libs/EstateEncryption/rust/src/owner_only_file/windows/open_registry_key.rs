//! The restrict's one open of an existing `HKEY_CURRENT_USER` subkey: the
//! named key itself (`REG_OPTION_OPEN_LINK`), never the key a registry link
//! at that name points to, with the rights every later call on it needs. The
//! key carries the owner-only descriptor its restrict writes, and is closed
//! once, on drop. Its impls are one per file under `open_registry_key/`:
//! `drop` and `open_key_security`.
//!
//! The calls are hand-declared FFI (`ffi`, K-10), hence `unsafe`; each block
//! says why it is sound. Type-checked from a Mac (`make check-windows`),
//! never run here.

use super::ffi::{
    Hkey, RegOpenKeyExW, HKEY_CURRENT_USER, KEY_QUERY_VALUE, READ_CONTROL, REG_OPTION_OPEN_LINK, WRITE_DAC,
    WRITE_OWNER,
};
use super::helpers::LocalBuffer;
use std::io;
use std::iter::once;

mod drop;
mod open_key_security;

/// An open `HKEY_CURRENT_USER` subkey and the owner-only descriptor to set
/// on it. Every check and the set run on this one key, so no name is looked
/// up again between them.
pub(super) struct OpenRegistryKey {
    key: Hkey,
    descriptor: LocalBuffer,
}

impl OpenRegistryKey {
    /// Open `HKEY_CURRENT_USER\subkey` once, as the key at that name and not
    /// the key a registry link there names, with `READ_CONTROL` (the owner),
    /// `WRITE_DAC` and `WRITE_OWNER` (the set) and `KEY_QUERY_VALUE` (the
    /// link check). A link above the final name is still followed. The key is
    /// never created. A nonzero status is its raw OS error: a missing key is
    /// `NotFound`, raw 2.
    pub(super) fn open_no_follow(subkey: &str, descriptor: LocalBuffer) -> io::Result<Self> {
        let wide: Vec<u16> = subkey.encode_utf16().chain(once(0)).collect();
        let rights = READ_CONTROL | WRITE_DAC | WRITE_OWNER | KEY_QUERY_VALUE;
        let mut key: Hkey = 0;
        // SAFETY: `wide` is NUL-terminated and outlives the call; `key` is a
        // valid out pointer the call writes the opened key to.
        let status =
            unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, wide.as_ptr(), REG_OPTION_OPEN_LINK, rights, &mut key) };
        if status != 0 {
            return Err(io::Error::from_raw_os_error(status));
        }
        Ok(Self { key, descriptor })
    }
}
