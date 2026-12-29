use persistence_kit::StorageError;

use crate::error::LocusKitError;
use crate::fact_source_regrade::REFUSAL_PREFIX;

/// The LocusKit error a drawer write returns for a re-grade refusal: the
/// refusal's detail as `InvalidContent`. Any other storage error is `None`.
pub(crate) fn refusal(error: &StorageError) -> Option<LocusKitError> {
    match error {
        StorageError::ConstraintViolation { detail } if detail.starts_with(REFUSAL_PREFIX) =>
            Some(LocusKitError::InvalidContent(detail.clone())),
        _ => None,
    }
}
