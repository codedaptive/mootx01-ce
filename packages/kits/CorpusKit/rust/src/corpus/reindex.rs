// reindex.rs: `Corpus::reindex`, retrains the basis on the full corpus.

use super::*;

impl Corpus {
    /// Retrain the embedding basis on the full corpus and re-embed every chunk.
    ///
    /// When the provider is trainable (RI/LSA):
    ///   1. gathers ALL chunk texts from the BundleStore,
    ///   2. trains the basis through the `TrainableEmbeddingBasis` seam
    ///      (`train_on_corpus`, which runs the provider's own train+finalize),
    ///   3. persists the serialized basis blob (UPSERT, one row per provider
    ///      key) with `now_millis` and the trained chunk count, and
    ///   4. re-embeds every chunk (binary lane v0 + float lane v1), REPLACING
    ///      stale vectors in place (delete-all then re-add — no duplicate rows).
    ///
    /// When the provider is NOT trainable, no basis is persisted; the chunks are
    /// simply (re)embedded so the call is a well-defined vector refresh. A
    /// trainable slot ALWAYS retrains from its empty-basis factory here, including
    /// after a restart. The factory is retained on reopen, so a restarted corpus can retrain.
    ///
    /// Deterministic: `now_millis` is the only clock source — never reads the
    /// system clock. Training is a pure function of the corpus texts and the
    /// provider's fixed seeds (the seam contract).
    ///
    /// `reindex` is the EXPLICIT retrain trigger. Implicit train triggers in
    /// `ingest` are:
    ///   (a) first-ingest: no basis persisted yet → train on the current corpus.
    ///   (b) growth retrain: basis is young (trained_chunk_count below
    ///       `PER_DOC_AUTO_RETRAIN_STABLE_CHUNK_THRESHOLD`) AND corpus has grown to
    ///       ≥ 2× trained_chunk_count → retrain on the full corpus. Stops once the
    ///       basis is stable. Prevents a rank-1 LSA SVD on a 1-doc first-ingest corpus.
    ///
    /// Above the stability threshold, `ingest` only folds new chunks onto the
    /// frozen basis; this method is the only way to retrain for a mature corpus.
    ///
    /// `now_millis`: Unix epoch in milliseconds for the basis `trained_at` stamp
    /// (converted to seconds) and the re-embedded vectors' filing timestamps.
    pub fn reindex(&self, now_millis: i64) -> CorpusKitResult<()> {
        self.reindex_with_budget(now_millis, &RetrainingBudget::unbounded()).map(|_| ())
    }
}
