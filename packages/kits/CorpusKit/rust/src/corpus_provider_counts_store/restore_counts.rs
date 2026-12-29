// restore_counts.rs: the counts restore over every stored layout.

use super::CorpusProviderCountsStore;
use crate::error::CorpusKitResult;
use std::sync::Arc;

impl CorpusProviderCountsStore {
    /// Restore a provider's maintained counts, preferring term rows and falling
    /// back to the legacy single blob.
    ///
    /// Preference order (highest to lowest):
    ///   1. **Migration-invalidation sentinel** — an empty `counts` blob written
    ///      by the upgrade migration to signal that the opaque per-provider
    ///      accumulator is no longer valid. Returns `Ok(false)` without touching
    ///      the provider; callers adopt the `doc_count`/`vocab_size` anchors from
    ///      the row and start training from zero. The counts are rebuilt when a
    ///      train attempt reads the sentinel as a restore miss and retrains that
    ///      slot from the corpus, forced or not.
    ///   2. **v4 integer-keyed pair** (`corpus_provider_term_dictionary` /
    ///      `corpus_provider_term_payload`) — the current layout.
    ///   3. **v3 text-keyed vocab rows** (`corpus_provider_vocab`) — legacy read
    ///      fallback; current persists leave these rows untouched.
    ///   4. **Legacy single blob** — the original format; used when neither term
    ///      table has entries for this model.
    ///
    /// "Empty at layers 2-4" means "not written in that layout", never "empty
    /// vocabulary.
    ///
    /// Returns `false` exactly when [`restore_misses`](Self::restore_misses)
    /// answers `true` for `provider`'s current frame: no counts row under the
    /// key, the invalidation sentinel, or a counts frame from another codec
    /// version. Callers treat `false` as "no usable counts, rebuild from the
    /// corpus".
    ///
    /// **Non-empty but undecodable blobs still propagate `DecodingFailure`.**
    /// The sentinel intercepts only the empty-slice case. A non-empty corrupt
    /// blob is the correct signal for genuine on-disk corruption and must not
    /// be silenced: swallowing it would discard real statistics without a word.
    pub fn restore_counts_into(
        &self,
        provider: &mut dyn crate::TrainableEmbeddingBasis,
        model_id: &str,
        model_version: &str,
    ) -> CorpusKitResult<bool> {
        self.restore_counts_from(provider, model_id, model_version, &self.storage.row_store())
    }

    /// Restore every counts layout through the caller's row handle, without opening a transaction.
    pub(crate) fn restore_counts_from(
        &self,
        provider: &mut dyn crate::TrainableEmbeddingBasis,
        model_id: &str,
        model_version: &str,
        row_store: &Arc<dyn persistence_kit::RowStore>,
    ) -> CorpusKitResult<bool> {
        // `provider` is a freshly constructed instance by contract (every caller
        // reconstructs one from the empty factory blob before restoring into it),
        // so its `serialize_counts()` is the small header-only frame the
        // format-version gate compares against.
        let current_frame = provider.serialize_counts();
        let Some(persisted) = Self::load_from(row_store, model_id, model_version)? else {
            return Ok(false);
        };
        // The miss decision is the one `restore_misses` makes, so a train
        // attempt's routing and this restore cannot disagree.
        if Self::persisted_counts_miss(Some(&persisted), &current_frame, model_id, model_version) {
            return Ok(false);
        }
        // Preference order: v4 integer-keyed pair → v3 term rows → legacy
        // blob. Empty at each layer means "not written in that layout",
        // never "empty vocabulary".
        let v4_terms = self.load_term_payloads_from(model_id, row_store)?;
        if !v4_terms.is_empty() {
            provider.restore_counts_from_parts(&persisted.counts, &v4_terms)?;
            return Ok(true);
        }
        let terms = self.load_vocab_from(model_id, model_version, row_store)?;
        if terms.is_empty() {
            provider.restore_counts(&persisted.counts)?;
        } else {
            provider.restore_counts_from_parts(&persisted.counts, &terms)?;
        }
        Ok(true)
    }
}
