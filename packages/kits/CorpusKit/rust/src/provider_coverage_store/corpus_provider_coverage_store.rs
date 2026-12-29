// corpus_provider_coverage_store.rs: `CorpusProviderCoverageStore`, its schema, constructor and coverage writes.

use crate::content::CorpusContentId;
use crate::error::CorpusKitError;
use persistence_kit::{ColumnDeclaration, SchemaDeclaration, Storage, TableDeclaration, TypedValue};
use std::collections::BTreeMap;
use std::sync::Arc;

/// Durable store over `corpus_provider_coverage`.
pub struct CorpusProviderCoverageStore {
    pub(super) storage: Arc<dyn Storage>,
}

impl CorpusProviderCoverageStore {
    pub fn schema_declaration() -> SchemaDeclaration {
        SchemaDeclaration::new(
            "CorpusKitProviderCoverage",
            1,
            vec![TableDeclaration::new(
                "corpus_provider_coverage",
                vec![
                    ColumnDeclaration::text("content_id"),
                    ColumnDeclaration::text("model_id"),
                    ColumnDeclaration::text("basis_digest"),
                    ColumnDeclaration::timestamp("updated_at"),
                ],
                vec!["content_id".to_string(), "model_id".to_string()],
            )],
        )
    }

    pub fn new(storage: Arc<dyn Storage>) -> Self {
        CorpusProviderCoverageStore { storage }
    }

    /// Upsert one batch of coverage rows. Idempotent; call AFTER the
    /// corresponding vector rows are durably written.
    pub fn mark_covered(
        &self,
        entries: &[(CorpusContentId, String, String)],
        now_millis: i64,
    ) -> Result<(), CorpusKitError> {
        self.mark_covered_into(entries, now_millis, &self.storage.row_store())
    }

    /// Transaction-scoped coverage write: the rows join the caller's open
    /// transaction (`txn.row_store()`), so a chunk's vector rows, coverage
    /// rows, and checkpoints commit together.
    pub fn mark_covered_into(
        &self,
        entries: &[(CorpusContentId, String, String)],
        now_millis: i64,
        rows: &Arc<dyn persistence_kit::RowStore>,
    ) -> Result<(), CorpusKitError> {
        for (content_id, model_id, basis_digest) in entries {
            let mut values = BTreeMap::new();
            values.insert("content_id".into(), TypedValue::Text(content_id.clone()));
            values.insert("model_id".into(), TypedValue::Text(model_id.clone()));
            values.insert("basis_digest".into(), TypedValue::Text(basis_digest.clone()));
            values.insert("updated_at".into(), TypedValue::Timestamp(now_millis));
            rows.upsert(
                "corpus_provider_coverage",
                values,
                &["content_id".to_string(), "model_id".to_string()],
            )
            .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        }
        Ok(())
    }
}
