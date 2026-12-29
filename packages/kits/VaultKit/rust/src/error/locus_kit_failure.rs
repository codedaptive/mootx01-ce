use locus_kit::error::LocusKitError;

use crate::error::VaultKitError;

pub(crate) fn locus_kit_failure(verb: &'static str, error: LocusKitError) -> VaultKitError {
    match error {
        LocusKitError::Storage(storage) => VaultKitError::StorageFailure {
            verb: verb.to_string(),
            class: storage.error_class(),
            reason: storage.to_string(),
        },
        other => VaultKitError::VerbError(format!("{other}")),
    }
}
