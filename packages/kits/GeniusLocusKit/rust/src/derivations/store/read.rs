//! `DerivationStore` reads: a staged result, the accepted result and a dangling pointer check.

use crate::derivations::*;
use super::helpers::{acceptance_id, integer, row, storage_error, text};

impl DerivationStore {

    pub fn result(&self, id: &str) -> Result<Option<DerivationResult>, DerivationStoreError> {
        read_result(id, self.storage.row_store().as_ref())
    }

    pub fn accepted(&self, work_key: &WorkKey) -> Result<Option<DerivationResult>, DerivationStoreError> {
        Ok(self.accepted_with_quality_rank(work_key)?.map(|(result, _)| result))
    }

    /// The result this device's acceptance pointer names for `work_key`, with
    /// the pointer's `quality_rank`: the rank this device accepted it at,
    /// device-local and never synced. `None` when no pointer exists or the
    /// result it names is gone; an error when the pointer does not match the
    /// result it names (as `accepted`). A pointer with no readable rank reads
    /// as rank 0.
    pub fn accepted_with_quality_rank(&self, work_key: &WorkKey)
        -> Result<Option<(DerivationResult, i64)>, DerivationStoreError> {
        let digest = work_key.digest()?;
        let Some(pointer) = row("derivation_acceptance", &acceptance_id(&digest)?, self.storage.row_store().as_ref()).map_err(storage_error)? else { return Ok(None); };
        let Some(id) = text(&pointer, "result_id") else { return Ok(None); };
        let Some(result) = self.result(id)? else { return Ok(None); };
        if result.work_key != *work_key || text(&pointer, "result_digest") != Some(result.result_digest.as_str())
            || text(&pointer, "source_revision_digest") != Some(work_key.source_revision.digest()?.as_str()) {
            return Err(DerivationStoreError::Invalid("accepted pointer mismatch".into()));
        }
        let rank = integer(&pointer, "quality_rank").unwrap_or(0);
        Ok(Some((result, rank)))
    }
    /// Whether the acceptance pointer for `work_key_digest` names a result
    /// row that is gone: a discard or retraction whose delete arrived by sync.
    pub fn acceptance_is_dangling(&self, work_key_digest: &str) -> Result<bool, DerivationStoreError> {
        let rows = self.storage.row_store();
        let Some(pointer) = row("derivation_acceptance", &acceptance_id(work_key_digest)?, rows.as_ref()).map_err(storage_error)? else { return Ok(false); };
        let Some(result_id) = text(&pointer, "result_id") else { return Ok(false); };
        Ok(row("derivation_results", result_id, rows.as_ref()).map_err(storage_error)?.is_none())
    }
}
