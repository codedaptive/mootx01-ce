use super::IdentityKeyUnavailableReason;

/// Errors thrown by `Estate` lifecycle and signing-identity methods.
///
/// Distinct from `LocusKitError` (substrate-layer SQLite and migration
/// faults), these cover manifest compatibility, owner credentials, and
/// identity key custody. Rust alone requires a host-supplied identity folder
/// for durable backends; Swift uses the Keychain.
#[derive(Debug, PartialEq)]
pub enum EstateError {
    /// A store failure carried as its diagnostic text: any store failure in
    /// `create`, `open`, `manifest` or `metadata`, a failure that is not a
    /// storage error in `meta` or `set_meta`, and a frozen estate with no
    /// root node.
    SubstrateUnavailable(String),

    /// A store operation in `meta` or `set_meta` failed with a storage error.
    /// The `StorageError` is kept so callers can match its class.
    Storage(persistence_kit::StorageError),

    /// A manifest key does not match the expected value. Per spec § 8.1:
    /// "ManifestMismatch — operation requires a manifest value not
    /// present (or incompatible)."
    ManifestMismatch {
        /// The manifest key that did not match (e.g. "bitmap_layout_version").
        key: String,
        /// The value found on disk.
        found: String,
        /// The value this build expects.
        expected: String,
    },

    /// `OwnerCredentials::owner_identifier` was empty. Raised before
    /// any database call is made so callers receive a structurally
    /// distinct error rather than a generic substrate failure.
    EmptyOwnerIdentifier,

    /// An identity store operation failed or refused an unsafe entry.
    /// The diagnostic names its path and cause, never private key bytes.
    IdentityKeyStore(String),

    /// A durable backend (or a store exposing no backend) needs an identity folder.
    IdentityFolderRequired,

    /// Exclusive storage refused an existing identity key for this estate.
    IdentityKeyExists {
        /// The estate whose key is already stored.
        estate_id: uuid::Uuid,
    },

    /// The cached identity cannot be used for signing.
    IdentityKeyUnavailable {
        /// The estate whose signing identity is unavailable.
        estate_id: uuid::Uuid,
        /// Non-federating posture, missing key, or a public-key mismatch.
        reason: IdentityKeyUnavailableReason,
    },
}
