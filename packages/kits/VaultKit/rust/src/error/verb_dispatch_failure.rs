use genius_locus_kit::{coordinator::VerbDispatchError, verbs::VerbError};

use crate::error::VaultKitError;

pub(crate) fn verb_dispatch_failure(error: VerbDispatchError) -> VaultKitError {
    match error {
        VerbDispatchError::Verb(VerbError::UnderlyingStorageFailure { verb, class, reason }) => {
            VaultKitError::StorageFailure { verb, class, reason }
        }
        other => VaultKitError::VerbError(format!("{other}")),
    }
}
