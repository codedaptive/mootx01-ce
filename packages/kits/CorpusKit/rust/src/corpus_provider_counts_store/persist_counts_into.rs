// persist_counts_into.rs: `CorpusProviderCountsStore::persist_counts_into`, the one write path choosing term rows or a blob.

use super::{is_invalidated_counts, CorpusProviderCountsStore, PersistedCounts};
use crate::error::CorpusKitResult;
use std::sync::Arc;

impl CorpusProviderCountsStore {
    /// Persist a provider's maintained counts, splitting them into term rows
    /// when the provider supports it and writing one blob when it does not.
    /// This is the ONLY place that decides between the two layouts. Every write
    /// path routes through it: a provider term-split by one path and
    /// blob-written by another would leave the two representations disagreeing
    /// for the same key, and the read side prefers term rows, so the blob write
    /// would silently lose.
    ///
    /// **Sentinel-preserving flush guard** — when the migration has invalidated
    /// the stored counts (empty-blob sentinel) and the in-memory accumulator is
    /// still empty (nothing has been accumulated since the migration), writing
    /// here would serialise a valid-but-empty accumulator blob over the sentinel,
    /// destroying the invalidation signal. The guard prevents that:
    ///
    /// The discriminator is the WRITE PATH, not the accumulator's size: only a
    /// full-corpus retrain (`clears_invalidation = true`) may replace the
    /// sentinel. See the guard body for why size alone was not enough.
    ///
    /// With the sentinel preserved, `restore_misses` answers `true` and
    /// `restore_counts_into` returns `Ok(false)`, so the next train attempt routes
    /// the slot to the corpus path (`Corpus(NoCountsRow)`), the full retrain the
    /// migration intends. A zero-vocabulary basis is never published over a
    /// trained basis.
    pub fn persist_counts_into(
        &self,
        provider: &dyn crate::TrainableEmbeddingBasis,
        model_id: &str,
        model_version: &str,
        document_count: usize,
        vocab_size: usize,
        updated_at_millis: i64,
        row_store: &Arc<dyn persistence_kit::RowStore>,
        clears_invalidation: bool,
    ) -> CorpusKitResult<()> {
        // Sentinel-preserving flush. Only a FULL-CORPUS retrain may replace the
        // migration-invalidation sentinel; every other write path leaves it
        // standing, whatever the accumulator holds.
        //
        // The flush is keyed on the write path, not on the accumulator's size. Between the
        // migration and the queued full reindex, any ingest puts a term in the fresh
        // accumulator; a size-keyed flush would then write a partial blob over the sentinel.
        // Because the migration keeps the old document-count anchor, a population guard could
        // accept that partial blob as complete and publish a basis trained on post-migration
        // content only, dropping the preexisting corpus from the index until a full rebuild.
        //
        // `clears_invalidation` is an explicit parameter rather than a default
        // so a new call site cannot acquire the right to clear the sentinel by
        // omission. Preserving it wrongly costs a rebuild; clearing it wrongly
        // costs recall.
        if !clears_invalidation {
            if let Some(stored) = Self::load_from(row_store, model_id, model_version)? {
                if is_invalidated_counts(&stored.counts) {
                    return Ok(());
                }
            }
        }

        match provider.decompose_counts() {
            Some((header, terms)) => {
                // `header` is a complete, decodable counts blob with an empty
                // map, so the column stays NOT NULL.
                let row = PersistedCounts {
                    model_id: model_id.to_string(),
                    model_version: model_version.to_string(),
                    counts: header,
                    document_count,
                    vocab_size,
                    updated_at_millis,
                };
                self.upsert_into(&row, row_store)?;
                self.replace_term_payloads_into(model_id, &terms, row_store)
            }
            None => {
                let row = PersistedCounts {
                    model_id: model_id.to_string(),
                    model_version: model_version.to_string(),
                    counts: provider.serialize_counts(),
                    document_count,
                    vocab_size,
                    updated_at_millis,
                };
                self.upsert_into(&row, row_store)?;
                self.delete_term_payloads_into(model_id, row_store)
            }
        }
    }
}
