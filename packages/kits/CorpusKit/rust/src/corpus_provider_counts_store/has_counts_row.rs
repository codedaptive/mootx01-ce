// has_counts_row.rs: `CorpusProviderCountsStore::has_counts_row`, the metadata-only row probe.

use super::CorpusProviderCountsStore;
use crate::error::{CorpusKitError, CorpusKitResult};

impl CorpusProviderCountsStore {
    /// Whether a counts row exists under `(model_id, model_version)`. A
    /// column-projected read of `model_id` only: it never loads the `counts`
    /// column, so the status poll (`basis_retrain_owed`) stays metadata-only
    /// (B-25). It does not see the sentinel or a stale frame; a train attempt
    /// detects those through [`restore_misses`](Self::restore_misses).
    pub(crate) fn has_counts_row(&self, model_id: &str, model_version: &str) -> CorpusKitResult<bool> {
        let rows = self
            .storage
            .row_store()
            .query_projected(
                "corpus_provider_counts",
                &["model_id"],
                Some(&Self::key_predicate(model_id, model_version)),
                &[],
                Some(1),
                None,
            )
            .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        Ok(!rows.is_empty())
    }
}
