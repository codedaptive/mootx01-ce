// telemetry/metric_names.rs — the canonical `geniuslocus.estate.*` and
// `glk.recall.*` metric names, one namespace of constants.

/// A per-estate mount state transition (mounted/quiesced/draining/unmounted).
/// Tagged: `estate_id`, `state`.
pub const MOUNT_STATE_TRANSITION: &str = "geniuslocus.estate.mount_state_transition";

/// A provisioning event (create + open + wiring) for a new estate.
/// Tagged: `estate_id`, `kind`.
pub const PROVISION: &str = "geniuslocus.estate.provision";

/// Snapshot of the estate's active drawer count at admission time.
/// Tagged: `estate_id`.
pub const NOUN_COUNT: &str = "geniuslocus.estate.noun_count";

/// A verb error crossing the GLK estate boundary in `remap`.
/// Tagged: `estate_id`, `verb`.
pub const VERB_ERROR: &str = "geniuslocus.estate.verb_error";

/// The dense float lane (Lane D) was dark for a recall query.
///
/// Emitted by `recall_scored_multi_lane` (Step 4.5) when
/// `float_nearest` returns any outcome other than `Hits`. The
/// `reason` tag carries the dark-lane classification:
/// `providerOptOut`, `noFloatRows`, or `storeError`. Use this
/// counter to detect misconfigured estates where the dense lane
/// is expected but consistently dark. Tagged: `estate_id`, `reason`.
pub const DENSE_LANE_DARK: &str = "glk.recall.dense_lane_dark";

// ── Stage-degradation counters (fail-loud degradation contract) ──
//
// Metric names are stable so cross-estate dashboards can aggregate them.

/// The Hamming vector lane's `find_nearest` call threw.
///
/// Emitted by `recall_scored_multi_lane` when `VectorStore::find_nearest`
/// fails (hybrid or unionBest lane with a registered vector store). The
/// query survives on locus and BM25 signals; the vector column is absent
/// from hit scores.
/// Tagged: `estate_id`, `lane` (hybrid | unionBest).
pub const VECTOR_HAMMING_DEGRADED: &str = "glk.recall.vectorHamming.findNearest_degraded";

/// The embedding call inside `recall_scored_multi_lane` threw.
///
/// Emitted when `Corpus::embed` fails during query-sketch preparation.
/// The vector lane is dark for this query — same downstream effect as
/// `VECTOR_HAMMING_DEGRADED`, but the failure happened one step earlier
/// (before `find_nearest` was called). Tagged: `estate_id`, `lane`.
pub const CORPUS_EMBED_DEGRADED: &str = "glk.recall.corpus.embed_degraded";

/// The union-best pool load (`Estate::get_drawers_matching_frame` over
/// the pool's ids) failed. The rows it was for stay in the result
/// without a drawer.
/// Tagged: `estate_id`.
pub const POOL_GET_DRAWERS_DEGRADED: &str = "glk.recall.pool.getDrawers_degraded";

/// The Hybrid extra-id load failed; the candidates it was for stay in the
/// result without a drawer. Tagged: `estate_id`.
pub const HYBRID_GET_DRAWERS_DEGRADED: &str = "glk.recall.hybrid.getDrawers_degraded";

/// The CorpusOnly by-id candidate load failed; the candidates stay in the
/// result without a drawer. Tagged: `estate_id`.
pub const CORPUS_ONLY_GET_DRAWERS_DEGRADED: &str = "glk.recall.corpusOnly.getDrawers_degraded";

/// The MMR working view's body read threw in `unionBest`.
///
/// Emitted when the `Full`-level read of the admissible pool's bodies
/// (`Estate::get_drawers_at`, the MMR view of a `Full` recall) fails; the
/// MMR runs on the sourceMask Jaccard proxy and the returned rows carry
/// no body.
/// Tagged: `estate_id`.
pub const POOL_HYDRATE_BODIES_MMR_DEGRADED: &str = "glk.recall.pool.hydrateBodies.mmr_degraded";

/// The returned rows' body read threw in `unionBest`.
///
/// Emitted when the `Full`-level read of the selected rows' bodies of a
/// `Structured` recall fails; the returned hits carry empty `content`.
/// Tagged: `estate_id`.
pub const POOL_HYDRATE_BODIES_RETURN_DEGRADED: &str = "glk.recall.pool.hydrateBodies.return_degraded";

// ── Scoring-fallback degradation counters ──
//
// These name a REQUESTED-SCORING fallback (not an exceptional stage
// failure): the requested scoring strategy is not a distinct implementation
// in that lane, so a simpler combiner was applied. The query succeeds; the
// result envelope names the fallback in `degraded_stages` so the caller
// knows the requested scoring was not the one applied. The genuinely-implemented
// combos (UnionBest+MatrixAware; Hybrid/CorpusOnly+Rrf) do NOT emit.

/// `MatrixAware` requested on `LocusOnly` (no matrix pass) → raw ordering.
/// Tagged: `estate_id`.
pub const LOCUS_ONLY_MATRIX_AWARE_FALLBACK: &str = "glk.recall.locusOnly.matrixAware_degraded";

/// `MatrixAware` requested on `CorpusOnly` (no matrix pass) → RRF fusion.
/// Tagged: `estate_id`.
pub const CORPUS_ONLY_MATRIX_AWARE_FALLBACK: &str = "glk.recall.corpusOnly.matrixAware_degraded";

/// `MatrixAware` requested on `Hybrid` (no matrix pass) → three-way RRF.
/// Tagged: `estate_id`.
pub const HYBRID_MATRIX_AWARE_FALLBACK: &str = "glk.recall.hybrid.matrixAware_degraded";

/// `Rrf` requested on `UnionBest` (no distinct RRF fusion) → raw lane score.
/// Tagged: `estate_id`.
pub const UNION_BEST_RRF_FALLBACK: &str = "glk.recall.unionBest.rrf_degraded";

/// `Discriminative` requested on `LocusOnly` (no dense lane) → raw bitmap order.
/// Tagged: `estate_id`.
pub const LOCUS_ONLY_DISCRIMINATIVE_FALLBACK: &str = "glk.recall.locusOnly.discriminative_degraded";

/// `Discriminative` requested on `CorpusOnly` (no discrimination pass) → RRF.
/// Tagged: `estate_id`.
pub const CORPUS_ONLY_DISCRIMINATIVE_FALLBACK: &str = "glk.recall.corpusOnly.discriminative_degraded";

/// `Discriminative` requested on `Hybrid` (no discrimination pass) → three-way RRF.
/// Tagged: `estate_id`.
pub const HYBRID_DISCRIMINATIVE_FALLBACK: &str = "glk.recall.hybrid.discriminative_degraded";
