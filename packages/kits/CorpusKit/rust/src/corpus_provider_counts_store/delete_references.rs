// delete_references.rs: the reference deletes, per generation and per identity.

use super::CorpusProviderCountsStore;
use crate::error::{CorpusKitError, CorpusKitResult};
use persistence_kit::{Column, StoragePredicate, TypedValue};

impl CorpusProviderCountsStore {
    pub fn delete_references_into(
        &self,
        model_id: &str,
        model_version: &str,
        row_store: &std::sync::Arc<dyn persistence_kit::RowStore>,
    ) -> CorpusKitResult<()> {
        let predicate = StoragePredicate::And(vec![
            StoragePredicate::Eq(
                Column::new("corpus_provider_count_references", "model_id"),
                TypedValue::Text(model_id.to_string()),
            ),
            StoragePredicate::Eq(
                Column::new("corpus_provider_count_references", "model_version"),
                TypedValue::Text(model_version.to_string()),
            ),
        ]);
        row_store
            .delete("corpus_provider_count_references", &predicate)
            .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        Ok(())
    }

    /// Delete one identity reference through the caller's transaction.
    pub fn delete_reference_into(
        &self,
        model_id: &str,
        model_version: &str,
        content_id: &str,
        row_store: &std::sync::Arc<dyn persistence_kit::RowStore>,
    ) -> CorpusKitResult<()> {
        let predicate = StoragePredicate::And(vec![
            StoragePredicate::Eq(
                Column::new("corpus_provider_count_references", "model_id"),
                TypedValue::Text(model_id.to_string()),
            ),
            StoragePredicate::Eq(
                Column::new("corpus_provider_count_references", "model_version"),
                TypedValue::Text(model_version.to_string()),
            ),
            StoragePredicate::Eq(
                Column::new("corpus_provider_count_references", "content_id"),
                TypedValue::Text(content_id.to_string()),
            ),
        ]);
        row_store
            .delete("corpus_provider_count_references", &predicate)
            .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        Ok(())
    }
}
