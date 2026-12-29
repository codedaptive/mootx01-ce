use super::nonnegative;
use crate::error::{CorpusKitError, CorpusKitResult};

/// Compute a non-wrapping successor without reserving it or mutating authority.
pub(crate) fn checked_successor(value: i64) -> CorpusKitResult<i64> {
    nonnegative(value)?
        .checked_add(1)
        .ok_or(CorpusKitError::IngestAccountingMaintenanceRequired)
}
