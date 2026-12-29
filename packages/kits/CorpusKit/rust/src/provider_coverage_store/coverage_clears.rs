// coverage_clears.rs: `CorpusProviderCoverageStore` per-content and whole-table coverage deletes.

use super::CorpusProviderCoverageStore;
use crate::error::CorpusKitError;
use persistence_kit::{Column, StoragePredicate, TypedValue};
use std::sync::Arc;

impl CorpusProviderCoverageStore {
    /// Remove one content's coverage rows (the removal/expunge path).
    pub fn clear(&self, content_id: &str) -> Result<(), CorpusKitError> {
        self.clear_into(content_id, &self.storage.row_store())
    }

    /// Delete one content ID's coverage through the caller's rows.
    pub(crate) fn clear_into(
        &self,
        content_id: &str,
        rows: &Arc<dyn persistence_kit::RowStore>,
    ) -> Result<(), CorpusKitError> {
        rows.delete(
            "corpus_provider_coverage",
            &StoragePredicate::Eq(
                Column::new("corpus_provider_coverage", "content_id"),
                TypedValue::Text(content_id.to_string()),
            ),
        )
        .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        Ok(())
    }

    /// Remove every coverage row (recall-index destruction).
    pub fn clear_all(&self) -> Result<(), CorpusKitError> {
        self.clear_all_into(&self.storage.row_store())
    }

    /// Delete all coverage through the caller's rows.
    pub(crate) fn clear_all_into(
        &self,
        rows: &Arc<dyn persistence_kit::RowStore>,
    ) -> Result<(), CorpusKitError> {
        rows.delete("corpus_provider_coverage", &StoragePredicate::IsTrue)
            .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        Ok(())
    }
}
