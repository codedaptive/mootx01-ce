//! Private Ed25519 identity custody, separate from estate metadata and db.key.
//!
//! Per LOCUSKIT_SPEC § B-17: one owner-only seed file per estate, without a backup. The file
//! rules mirror EstateEncryption's private db.key helpers; that crate exposes
//! no public helper for this storage boundary.

mod file_estate_identity_key_store;
mod file_estate_identity_key_store_inherent;
mod file_estate_identity_key_store_trait_impl;
mod in_memory_estate_identity_key_store;
mod in_memory_estate_identity_key_store_inherent;
mod in_memory_estate_identity_key_store_trait_impl;
// Platform ABI constants, matching EstateEncryption's private db.key reader.
#[cfg(unix)]
mod open_flags;
mod store_error;
mod sync_folder;

pub use file_estate_identity_key_store::FileEstateIdentityKeyStore;
pub use in_memory_estate_identity_key_store::InMemoryEstateIdentityKeyStore;

use crate::estate_types::EstateError;
use ed25519_dalek::SigningKey;
use uuid::Uuid;

/// Persists an estate's private signing key outside the manifest, by estate UUID.
pub trait EstateIdentityKeyStore: Send + Sync {
    /// Load the key, or return `None` if absent. Never creates a folder or file.
    fn load_private_key(&self, estate_id: Uuid) -> Result<Option<SigningKey>, EstateError>;

    /// Store a key without replacing any existing entry.
    ///
    /// Returns `EstateError::IdentityKeyExists` when the estate already has a key.
    fn store_private_key(&self, key: &SigningKey, estate_id: Uuid) -> Result<(), EstateError>;

    /// Remove the key. An absent key is not an error; non-regular entries are refused.
    fn delete_private_key(&self, estate_id: Uuid) -> Result<(), EstateError>;
}
