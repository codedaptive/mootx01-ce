// upsert_reference_into.rs: `CorpusProviderCountsStore::upsert_reference_into`, the reference delta write.

use super::{reference_ext, CorpusProviderCountsStore, PersistedCountsReference};
use crate::error::{CorpusKitError, CorpusKitResult};
use persistence_kit::TypedValue;
use std::collections::BTreeMap;

impl CorpusProviderCountsStore {
    /// Insert an idempotent reference delta through the caller's transaction.
    /// No canonical text or token inventory is stored in this row.
    pub fn upsert_reference_into(
        &self,
        row: &PersistedCountsReference,
        row_store: &std::sync::Arc<dyn persistence_kit::RowStore>,
    ) -> CorpusKitResult<()> {
        let mut values = BTreeMap::new();
        values.insert("model_id".into(), TypedValue::Text(row.model_id.clone()));
        values.insert(
            "model_version".into(),
            TypedValue::Text(row.model_version.clone()),
        );
        values.insert(
            "content_id".into(),
            TypedValue::Text(row.content_id.clone()),
        );
        values.insert("revision".into(), TypedValue::Int(row.revision));
        values.insert("digest".into(), TypedValue::Text(row.digest.clone()));
        values.insert(
            "updated_at".into(),
            TypedValue::Timestamp(row.updated_at_millis),
        );
        values.insert(
            "ext".into(),
            reference_ext(row).map(TypedValue::Json).unwrap_or(TypedValue::Null),
        );
        row_store
            .upsert(
                "corpus_provider_count_references",
                values,
                &[
                    "model_id".to_string(),
                    "model_version".to_string(),
                    "content_id".to_string(),
                ],
            )
            .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        Ok(())
    }
}
