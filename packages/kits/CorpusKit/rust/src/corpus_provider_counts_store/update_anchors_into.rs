// update_anchors_into.rs: `CorpusProviderCountsStore::update_anchors_into`, the anchor-only row update.

use super::CorpusProviderCountsStore;
use crate::error::{CorpusKitError, CorpusKitResult};
use persistence_kit::{Column, StoragePredicate, TypedValue};
use std::collections::BTreeMap;

impl CorpusProviderCountsStore {
    /// Persist the maintained-count anchors (document count + vocabulary) on
    /// the provider's counts row WITHOUT rewriting the base blob. The anchors
    /// commit in the SAME transaction as the reference mutation they reflect,
    /// so a process restart reads exactly the anchors the live process held —
    /// the governor's threshold decision is restart-deterministic. Returns
    /// false when the generation has no counts row yet (bootstrap edge; the
    /// caller upserts the full row instead).
    pub fn update_anchors_into(
        &self,
        model_id: &str,
        model_version: &str,
        document_count: usize,
        vocab_size: usize,
        row_store: &std::sync::Arc<dyn persistence_kit::RowStore>,
    ) -> CorpusKitResult<bool> {
        let mut values = BTreeMap::new();
        values.insert("doc_count".into(), TypedValue::Int(document_count as i64));
        values.insert("vocab_size".into(), TypedValue::Int(vocab_size as i64));
        let predicate = StoragePredicate::And(vec![
            StoragePredicate::Eq(
                Column::new("corpus_provider_counts", "model_id"),
                TypedValue::Text(model_id.to_string()),
            ),
            StoragePredicate::Eq(
                Column::new("corpus_provider_counts", "model_version"),
                TypedValue::Text(model_version.to_string()),
            ),
        ]);
        let updated = row_store
            .update("corpus_provider_counts", values, &predicate)
            .map_err(|error| CorpusKitError::StoreUnavailable(error.to_string()))?;
        Ok(updated > 0)
    }
}
