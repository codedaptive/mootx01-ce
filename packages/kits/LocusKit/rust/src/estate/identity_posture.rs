use crate::estate_identity_key_store::EstateIdentityKeyStore;
use std::sync::Arc;

/// The signing-identity posture of one open (Rust-only; Swift uses named arguments).
///
/// Frozen opens skip identity custody regardless of this posture.
#[derive(Clone)]
pub enum IdentityPosture {
    /// Non-federating: never reads, writes, or deletes an identity key.
    Off,
    /// Federating with backend-selected custody.
    ///
    /// An in-memory backend gets a fresh in-memory key store; any supplied folder
    /// is ignored. Every other backend, including `storage() == None`, requires
    /// the host's per-user identity folder or returns `IdentityFolderRequired`.
    Federating {
        /// Host-provided folder for durable identity custody.
        identity_folder: Option<std::path::PathBuf>,
    },
    /// Federating with explicitly shared custody, useful for tests and reopens.
    FederatingWithStore(Arc<dyn EstateIdentityKeyStore>),
}
