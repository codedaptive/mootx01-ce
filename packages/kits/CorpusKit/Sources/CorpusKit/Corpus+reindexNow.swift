// Corpus+reindexNow.swift
//
// `reindex(now:)`: the explicit retrain trigger with no work budget; it runs
// `reindex(now:budget:)` (Corpus+reindex.swift) with `.unbounded`.

import Foundation

extension Corpus {
    /// Retrain the embedding basis on the full corpus and re-embed every chunk.
    ///
    /// When the configured provider is trainable (RI/LSA), this:
    ///   1. gathers ALL chunk texts from the BundleStore,
    ///   2. trains the basis on them through the `TrainableEmbeddingBasis` seam
    ///      (`trainOnCorpus(texts:)`, which runs the provider's own
    ///      train+finalize sequence — RI no finalize, LSA finalize),
    ///   3. persists the serialized basis blob (UPSERT, one row per provider
    ///      key) with `now` and the trained chunk count, and
    ///   4. re-embeds every chunk (binary lane v0 + float lane v1) under the
    ///      provider's modelID, REPLACING stale vectors in place (delete-all
    ///      then re-add per chunk — no duplicate rows).
    ///
    /// When the provider is NOT trainable (deterministic / NL),
    /// no basis is persisted; the chunks are simply (re)embedded so the call is
    /// still a well-defined "refresh the vectors" operation.
    ///
    /// Deterministic: `now` is the only clock source — the engine never calls
    /// `Date()`. Training itself is a pure function of the corpus texts and the
    /// provider's fixed seeds (the seam contract), so the persisted basis and
    /// the resulting vectors are reproducible and cross-port identical.
    ///
    /// `reindex` is the EXPLICIT retrain trigger. Implicit train triggers in
    /// `ingest` are:
    ///   (a) first-ingest: no basis persisted yet → train on the current corpus.
    ///   (b) growth retrain: basis is young (trainedChunkCount below
    ///       `perDocAutoRetrainStableChunkThreshold`) AND corpus has grown to ≥ 2×
    ///       trainedChunkCount → retrain on the full corpus. Stops once the basis
    ///       is stable. Prevents a rank-1 LSA SVD from persisting on a 1-doc
    ///       first-ingest corpus.
    ///
    /// Above the stability threshold, `ingest` only folds new chunks onto the
    /// frozen basis; this method is the only way to retrain for a mature corpus.
    ///
    /// - Parameter now: wall-clock time for the basis `trained_at` stamp and the
    ///   re-embedded vectors' filing timestamps. Pass `now` from the caller;
    ///   never call `Date()` inside the engine.
    public func reindex(now: Date) async throws {
        _ = try await reindex(now: now, budget: .unbounded)
    }
}
