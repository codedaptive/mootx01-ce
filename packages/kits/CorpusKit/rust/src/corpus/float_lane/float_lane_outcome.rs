/// Observable outcome of a `Corpus::float_nearest` call.
///
/// Dark outcomes are EXPECTED degradations; the caller degrades gracefully. `StoreError` is NOT
/// expected: the error description is emitted via `eprintln!` (this port has no OSLog) and
/// counted via `corpus.float_lane.store_error` so failures are never swallowed.
///
/// Callers must never treat a dark outcome as a failure. A dark dense lane
/// means the query continues on other lanes only.
#[derive(Debug)]
pub enum FloatLaneOutcome {
    /// Lane ran and returned at least one ranked hit.
    ///
    /// Contains `(item_id, cosine_similarity)` pairs nearest-first.
    /// `item_id` == `source_id` at ingest time (drawer ID in the GLK context).
    /// Similarity ∈ \[−1, 1\], 1.0 = identical direction.
    Hits(Vec<(String, f32)>),

    /// Provider opted out — expected, not an error.
    ///
    /// The provider's `embed_float` errored (it has no float lane). This is
    /// the normal outcome for `EmbeddingModelConfig::Deterministic` on
    /// providers that do not override `embed_float`. The dense lane is dark;
    /// all other lanes are unaffected.
    UnavailableProviderOptOut,

    /// No float rows stored — expected when ingest has not run with a
    /// float-capable provider. Dense lane is dark; other lanes unaffected.
    UnavailableNoFloatRows,

    /// Trained distributional provider, but all query tokens were
    /// out-of-vocabulary (OOV) — expected, not an error.
    ///
    /// The provider HAS a trained basis (vocab is non-empty) but none of
    /// the query's tokens appear in it. The recall result is identical to
    /// `UnavailableProviderOptOut` (empty dense lane), but the reason is
    /// different: the provider CAN produce float vectors; the query simply
    /// did not hit the vocabulary.
    ///
    /// Surface string: `dense_lane:dark:vocabMiss`.
    UnavailableNoVocabHit,

    /// Query was empty or `limit` was zero — the call was a no-op.
    ///
    /// No telemetry emitted: the guard fired before any store access.
    EmptyQuery,

    /// Vector store threw during `find_nearest_float`.
    ///
    /// NOT an expected degradation. The error is printed via `eprintln!` (this port has no OSLog)
    /// and counted via `corpus.float_lane.store_error` so dashboards surface it.
    /// The query continues on other lanes — this degrades, never fails.
    StoreError(String),
}
