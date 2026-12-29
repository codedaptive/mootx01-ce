// deletions.rs: `CorpusIndexStateStore` hard deletes (expunge, rebuild and destroy paths).

use super::CorpusIndexStateStore;
use crate::error::CorpusKitError;
use crate::index_state_operational::{INDEX_BIT_REMOVED, INDEX_BIT_SHARED_ROWS_RETAINED};
use persistence_kit::{Column, StoragePredicate, TypedValue};
use std::sync::Arc;

impl CorpusIndexStateStore {
    // MARK: - Deletions (hard expunge only)

    /// Hard-delete one content ID's checkpoint (expunge path).
    /// The normal remove path is `soft_remove`.
    pub fn clear(&self, content_id: &str) -> Result<(), CorpusKitError> {
        self.clear_into(content_id, &self.storage.row_store())
    }

    /// Hard-delete one checkpoint through the caller's rows.
    pub(crate) fn clear_into(
        &self,
        content_id: &str,
        rows: &Arc<dyn persistence_kit::RowStore>,
    ) -> Result<(), CorpusKitError> {
        rows.delete(
            "corpus_index_state",
            &StoragePredicate::Eq(
                Column::new("corpus_index_state", "content_id"),
                TypedValue::Text(content_id.to_string()),
            ),
        )
        .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        Ok(())
    }

    /// Hard-delete every checkpoint (index rebuild from scratch).
    pub fn clear_all(&self) -> Result<(), CorpusKitError> {
        self.clear_all_into(&self.storage.row_store())
    }

    /// Hard-delete all checkpoints through the caller's rows.
    pub(crate) fn clear_all_into(
        &self,
        rows: &Arc<dyn persistence_kit::RowStore>,
    ) -> Result<(), CorpusKitError> {
        rows.delete("corpus_index_state", &StoragePredicate::IsTrue)
            .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        Ok(())
    }

    /// Hard-delete every checkpoint except the tombstones the release sweep
    /// still owes (removed and bit 16 both set). The destroy path uses this so
    /// those tombstones survive until the next reconcile deletes their rows.
    pub fn clear_all_except_retained_tombstones(&self) -> Result<(), CorpusKitError> {
        self.clear_all_except_retained_tombstones_into(&self.storage.row_store())
    }

    /// Delete checkpoints except removed rows retaining shared rows through the caller's rows.
    pub(crate) fn clear_all_except_retained_tombstones_into(
        &self,
        rows: &Arc<dyn persistence_kit::RowStore>,
    ) -> Result<(), CorpusKitError> {
        let bitmap = Column::new("corpus_index_state", "operational_bitmap");
        rows.delete(
            "corpus_index_state",
            &StoragePredicate::Not(Box::new(StoragePredicate::BitmaskAll {
                column: bitmap,
                mask: INDEX_BIT_REMOVED | INDEX_BIT_SHARED_ROWS_RETAINED,
            })),
        )
        .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        Ok(())
    }
}
