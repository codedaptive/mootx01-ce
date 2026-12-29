// counts_row_key.rs: the counts row key predicate and keyed query shared by the row reads.

use super::CorpusProviderCountsStore;
use crate::error::{CorpusKitError, CorpusKitResult};
use persistence_kit::{Column, StoragePredicate, StorageRow, TypedValue};
use std::sync::Arc;

impl CorpusProviderCountsStore {
    /// The `corpus_provider_counts` row key: `(model_id, model_version)`.
    /// Shared by `query_key_from` and `has_counts_row`.
    pub(super) fn key_predicate(model_id: &str, model_version: &str) -> StoragePredicate {
        StoragePredicate::And(vec![
            StoragePredicate::Eq(
                Column::new("corpus_provider_counts", "model_id"),
                TypedValue::Text(model_id.to_string()),
            ),
            StoragePredicate::Eq(
                Column::new("corpus_provider_counts", "model_version"),
                TypedValue::Text(model_version.to_string()),
            ),
        ])
    }

    /// Query `corpus_provider_counts` through a caller-supplied row store and
    /// return the raw storage rows for this provider key.
    ///
    /// Both `query_key` and the flush guard's `load_from` path share this single
    /// predicate definition. `query_key` passes the store's own handle for
    /// standalone reads. `load_from` passes the caller's transaction handle so the
    /// precondition check reads the same transactional view the write will land in.
    pub(super) fn query_key_from(
        row_store: &Arc<dyn persistence_kit::RowStore>,
        model_id: &str,
        model_version: &str,
    ) -> CorpusKitResult<Vec<StorageRow>> {
        let predicate = Self::key_predicate(model_id, model_version);
        row_store
            .query(
                "corpus_provider_counts",
                Some(&predicate),
                &[],
                Some(1),
                None,
            )
            .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))
    }
}
