use super::{EstateError, IdentityKeyUnavailableReason};

impl std::fmt::Display for EstateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EstateError::SubstrateUnavailable(msg) => {
                write!(f, "SubstrateUnavailable: {}", msg)
            }
            EstateError::Storage(error) => write!(f, "{error}"),
            EstateError::ManifestMismatch {
                key,
                found,
                expected,
            } => {
                write!(
                    f,
                    "ManifestMismatch: key='{}' found='{}' expected='{}'",
                    key, found, expected
                )
            }
            EstateError::EmptyOwnerIdentifier => {
                write!(f, "EmptyOwnerIdentifier")
            }
            EstateError::IdentityKeyStore(message) => write!(f, "{message}"),
            EstateError::IdentityFolderRequired => write!(f, "federating open of a durable estate requires an identity folder"),
            EstateError::IdentityKeyExists { estate_id } => write!(f, "estate {estate_id} already has a stored identity key"),
            EstateError::IdentityKeyUnavailable { estate_id, reason } => match reason {
                IdentityKeyUnavailableReason::NotFederating => write!(f, "estate {estate_id} was opened without federation; it has no signing identity"),
                IdentityKeyUnavailableReason::Absent => write!(f, "estate {estate_id} has no identity key in its key store"),
                IdentityKeyUnavailableReason::Mismatch { manifest_public_key, stored_public_key } => write!(f, "estate {estate_id} identity key does not match the manifest ed25519_public_key (manifest {manifest_public_key}, stored {stored_public_key})"),
            },
        }
    }
}
