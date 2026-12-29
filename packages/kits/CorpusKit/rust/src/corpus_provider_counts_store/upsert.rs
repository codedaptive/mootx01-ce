// upsert.rs: the counts row upsert, on the store's handle or the caller's.

use super::{CorpusProviderCountsStore, PersistedCounts};
use crate::error::{CorpusKitError, CorpusKitResult};
use persistence_kit::TypedValue;
use std::collections::BTreeMap;

impl CorpusProviderCountsStore {
    /// Insert or replace the counts row for a provider key. Keyed by the
    /// composite primary key: an incremental update replaces the prior counts in
    /// place. `updated_at_millis` is the caller's `now` in epoch milliseconds
    /// (determinism), written as `TypedValue::Timestamp` without conversion.
    pub fn upsert(&self, row: &PersistedCounts) -> CorpusKitResult<()> {
        self.upsert_into(row, &self.storage.row_store())
    }

    /// Transaction-scoped variant: write through the CALLER's row store so
    /// the counts row commits atomically with its basis row.
    pub fn upsert_into(
        &self,
        row: &PersistedCounts,
        row_store: &std::sync::Arc<dyn persistence_kit::RowStore>,
    ) -> CorpusKitResult<()> {
        let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
        values.insert("model_id".into(), TypedValue::Text(row.model_id.clone()));
        values.insert(
            "model_version".into(),
            TypedValue::Text(row.model_version.clone()),
        );
        values.insert("counts".into(), TypedValue::Blob(row.counts.clone()));
        values.insert(
            "doc_count".into(),
            TypedValue::Int(row.document_count as i64),
        );
        values.insert("vocab_size".into(), TypedValue::Int(row.vocab_size as i64));
        values.insert(
            "updated_at".into(),
            TypedValue::Timestamp(row.updated_at_millis),
        );
        row_store
            .upsert(
                "corpus_provider_counts",
                values,
                &["model_id".to_string(), "model_version".to_string()],
            )
            .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        Ok(())
    }
}
