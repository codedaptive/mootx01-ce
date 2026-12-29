//! `vault_import_lower_error`: a VaultKit import failure as the lower's typed error.

use vault_kit::VaultKitError;

use crate::v2::data_mobility::{storage_refusal, V2ImportLowerError};

/// The lower error for a VaultKit import failure, read from the failure's
/// storage class and never from its text: busy or unavailable storage is
/// `Storage`, every other failure is `Unavailable`. `cause` is carried as
/// given.
pub(crate) fn vault_import_lower_error(failure: &VaultKitError, cause: String) -> V2ImportLowerError {
    let refusal = match failure {
        VaultKitError::StorageFailure { class, .. } => storage_refusal(*class),
        _ => None,
    };
    match refusal {
        Some(refusal) => V2ImportLowerError::Storage { refusal, cause },
        None => V2ImportLowerError::Unavailable(cause),
    }
}
