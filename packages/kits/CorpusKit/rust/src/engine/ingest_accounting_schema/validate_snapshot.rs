use super::CorpusAccountingSnapshot;
use crate::error::{CorpusKitError, CorpusKitResult};

/// Require exact identity, membership and counter equality; never rebase a stale token.
pub(crate) fn validate_snapshot(
    expected: &CorpusAccountingSnapshot,
    current: &CorpusAccountingSnapshot,
) -> CorpusKitResult<()> {
    if expected != current {
        return Err(CorpusKitError::IngestAccountingMaintenanceRequired);
    }
    Ok(())
}
