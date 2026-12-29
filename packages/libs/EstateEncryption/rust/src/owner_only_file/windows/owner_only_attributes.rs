//! The owner-only `SECURITY_ATTRIBUTES` for the registry backup subkey, kept
//! together with the descriptor it points at.

use super::ffi::{SecurityAttributes, SECURITY_ATTRIBUTES_SIZE};
use super::helpers::LocalBuffer;
use super::user_sid::owner_only_descriptor;
use std::ffi::c_void;
use std::io;

/// Security attributes naming only the user this process runs as, and the
/// descriptor they point at, freed when this drops. The descriptor lives in
/// system memory, so moving the guard keeps the pointer valid; a pointer from
/// `as_ptr` is valid while the guard lives.
pub(crate) struct OwnerOnlyAttributes {
    _descriptor: LocalBuffer,
    attributes: SecurityAttributes,
}

impl OwnerOnlyAttributes {
    /// For a registry key: owner the user, a protected list with one entry
    /// granting the user `KA` (`KEY_ALL_ACCESS`). No entry flags: nothing is
    /// created under the key, and its values carry no list of their own. A
    /// failure is `owner-only access list: <call> failed: <os>`.
    pub(crate) fn for_registry_key() -> io::Result<Self> {
        let descriptor = owner_only_descriptor("KA", "")?;
        let attributes = SecurityAttributes {
            length: SECURITY_ATTRIBUTES_SIZE,
            security_descriptor: descriptor.0,
            inherit_handle: 0,
        };
        Ok(Self { _descriptor: descriptor, attributes })
    }

    /// The `SECURITY_ATTRIBUTES` pointer a create call takes.
    pub(crate) fn as_ptr(&self) -> *const c_void {
        std::ptr::from_ref(&self.attributes).cast()
    }
}
