// GLKRecallRequest: a fully-specified recall request at the GLK surface. Its
// constructor and builders live in `glk_recall_request/builders.rs`.

use locus_kit::filter::RecallFrame;

use crate::recall::{GLKRecallMode, GLKRecallScoring, GLKSubSpanScoring, RecallFallbackPolicy, RecallOrigin, RecallShape};

mod builders;

/// A fully-specified recall request at the GLK surface.
///
/// Callers that do not need explicit mode/scoring control use the legacy
/// `coordinator.recall(handle, frame, now)` method, which returns a plain
/// `Vec<Drawer>`. This type is the richer scored path.
#[derive(Debug, Clone)]
pub struct GLKRecallRequest {
    /// The LocusKit filter chain, hydration level, ordering, and limit.
    pub frame: RecallFrame,
    /// Which recall lane to use.
    pub mode: GLKRecallMode,
    /// Scoring strategy to apply after lane recall.
    pub scoring: GLKRecallScoring,
    /// Maximum number of hits to return.
    pub limit: usize,
    /// What to do if the requested lane is unavailable.
    pub fallback: RecallFallbackPolicy,
    /// Optional free-text query for BM25 and vector lanes.
    ///
    /// When non-None, the BM25 and vector lanes use this text. When None,
    /// both lanes return empty candidate sets and the result falls back to
    /// the locus lane (for hybrid) or empty (for corpusOnly). Defaults to
    /// None for backward compatibility with locusOnly callers.
    pub query_text: Option<String>,
    /// How many rows to record as recall-trace rows in the reward cycle.
    ///
    /// When set, the coordinator caps its central trace write at this value
    /// instead of `limit`. Ignored unless `origin == External` and the handle
    /// is not frozen (B-10a).
    pub trace_limit: Option<usize>,
    /// Whether this recall originates from an external consumer or an
    /// internal system process.
    ///
    /// B-10a enforcement: only external recalls on non-frozen handles may
    /// write recall-trace rows. Defaults to `Internal`.
    pub origin: RecallOrigin,
    /// Optional SIGNED per-lane steering for the RRF fusion.
    ///
    /// When non-None, the coordinator multiplies each fusion lane's reciprocal-rank
    /// mass by that lane's signed weight from the shape before the per-id sum:
    /// `w > 0` forwards, `w == 0` excludes, `w < 0` suppresses (demotes the lane's
    /// high-ranked candidates). It may also override the candidate-pool depth
    /// (`frontier_k`). See `RecallShape` for the lane-key scheme and semantics.
    ///
    /// When None (the default), fusion uses uniform positive weights: every lane
    /// at weight `1.0`.
    pub recall_shape: Option<RecallShape>,
    /// Door identity for the reward-cycle trace rows:
    /// the tool or recipe that issued this recall (e.g. "memory_search").
    /// Recorded verbatim into `recall_trace.door` for external-origin
    /// requests. None writes a NULL door. No query text is ever stored
    /// (privacy ruling 2026-08-20).
    pub door: Option<String>,
    /// Composition identity for the reward-cycle trace rows: the caller's
    /// composition name where the caller knows one. When None the
    /// coordinator records "<mode>/<scoring>".
    pub composition: Option<String>,
    /// Optional per-call candidate-pool depth override.
    ///
    /// When non-None this overrides BOTH the coordinator's computed default AND
    /// any `RecallShape.frontier_k` the request carries — the precedence is:
    ///
    ///   request.frontier_k > recall_shape.frontier_k > engine formula
    ///
    /// Clamped to `[RecallShape::FRONTIER_K_FLOOR, RecallShape::FRONTIER_K_CEILING]`
    /// (`[64, 256]`). None falls through to the shape override or the formula
    /// `min(max(limit * 4, 64), 256)`.
    pub frontier_k: Option<usize>,

    // ── Anomalous-flag admission gate (§11.18, 2026-08-20) ──────────────────

    /// Optional anomalous-flag admission gate (§11.18 anomalous-flag recall
    /// prefilter).
    ///
    /// Applied BEFORE scoring at candidate admission in the coordinator:
    /// - `None`  — no filtering; all candidates admitted (default, back-compat,
    ///   byte-identical to requests without this parameter).
    /// - `Some(true)`  — admit ONLY anomalous drawers (bit 26 set).
    /// - `Some(false)` — EXCLUDE anomalous drawers (bit 26 clear).
    pub anomalous_filter: Option<bool>,

    /// ADR-027 D3: the per-call override of the `chest_recall_diversity`
    /// estate preference. `Some(true)` makes the diversity rerank treat two
    /// candidates in one container as one topic for this call, `Some(false)`
    /// switches that off for this call, `None` (the default) reads the
    /// preference. Set from ARIA's `chest_diversity` global modifier.
    pub chest_diversity: Option<bool>,

    /// Whether the step 5.8 sub-span dense refinement runs for this request.
    ///
    /// `Off` (what `new()` sets) leaves the dense column as the dense lane
    /// produced it. `On` runs `score_sub_spans` on the unionBest matrixAware
    /// pipeline when a corpus is registered and the request carries query
    /// text, and blends `max(dense, sub_span_max_cosine)`. Every internal
    /// caller sets this explicitly.
    pub sub_span_scoring: GLKSubSpanScoring,

    /// The cross-encoder portion of the caller's recall strategy decision.
    ///
    /// `None` (what `new()` sets) and `Bypass` leave the final order as fused
    /// and produce byte-identical hits; `None` also leaves
    /// `GLKRecallResult::cross_encoder` None. `Apply` scores the cross column
    /// of the UnionBest lane (`cross_encoder_stage`) over the pool the
    /// server's candidate pick takes, under the recall effort level's limits
    /// (each replaced by its manifest key), and lets the Ranker's
    /// `CrossRerank` formula lead with the scored rows, or degrades with a
    /// reason when it cannot. The ARIA verb surface does not
    /// carry it yet; internal callers set it explicitly.
    pub rerank_directive: Option<corpus_kit::encoder::RerankDirective>,
}
