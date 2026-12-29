// Over 150 lines: the stored properties and the public init cannot be separated.

import CorpusKit
import LocusKit

/// A fully-specified recall request at the GLK surface.
///
/// `GLKRecallRequest` is the primary entry point for the Recall Director.
/// All five behavioural parameters
/// (`mode`, `scoring`, `limit`, `fallback`, `origin`) are required — every
/// caller names its lane explicitly.
public struct GLKRecallRequest: Sendable {
    /// The LocusKit filter chain, hydration level, ordering, and limit.
    public let frame: LocusKit.RecallFrame
    /// Which recall lane to use.
    public let mode: GLKRecallMode
    /// Scoring strategy to apply after lane recall.
    public let scoring: GLKRecallScoring
    /// Maximum number of hits to return.
    public let limit: Int
    /// What to do if the requested lane is unavailable.
    public let fallback: RecallFallbackPolicy
    /// Optional free-text query for the BM25 and vector lanes.
    ///
    /// When non-nil, the BM25 lane tokenises this text and scores against the
    /// registered corpus; the vector lane embeds it to find Hamming-nearest
    /// engrams. When nil, both lanes return empty candidate sets and the result
    /// falls back to the locus lane (for hybrid) or empty (for corpusOnly).
    public let queryText: String?
    /// How many rows to record as recall-trace rows in the reward cycle.
    ///
    /// When set, the RecallDirector's central trace writer caps the write to
    /// this many of the result's leading hits instead of `limit`. This lets
    /// pool-fetching callers decouple the coarse candidate pool (`limit =
    /// poolSize`) from the reward-cycle trace budget (`traceLimit = final limit
    /// returned to the caller`). The pool is the scan width; the trace budget
    /// is what the caller actually receives — writing ~500 trace rows for a
    /// limit-20 query inflates the trace table ~25× for no benefit.
    ///
    /// When nil, the trace budget falls back to `request.limit` — but ONLY
    /// when `origin == .external` and the handle is not frozen. Internal requests
    /// and frozen handles write zero trace rows regardless of this field (B-10a).
    public let traceLimit: Int?
    /// Whether this recall originates from an external consumer or an internal
    /// system process.
    ///
    /// B-10a enforcement: only external recalls on non-frozen handles may write
    /// recall-trace rows. Internal reads (dreaming, standing signals, recipes,
    /// migration, etc.) write none. The ARIA_MCP boundary is the ONLY place that passes
    /// `.external`; all other callers pass `.internal` explicitly.
    public let origin: RecallOrigin
    /// Optional SIGNED per-lane steering for the RRF fusion.
    ///
    /// When non-nil, the RecallDirector multiplies each fusion lane's
    /// reciprocal-rank mass by that lane's signed weight from the shape before the
    /// per-id sum: `w > 0` forwards, `w == 0` excludes, `w < 0` suppresses
    /// (demotes the lane's high-ranked candidates). It may also override the
    /// candidate-pool depth (`frontierK`). See `RecallShape` for the lane-key
    /// scheme and the exact signed-weight semantics.
    ///
    /// When nil (the default), fusion uses uniform positive weights — every lane
    /// at weight `1.0`. An absent shape changes nothing (back-compat contract).
    public let recallShape: RecallShape?

    /// Door identity for the reward-cycle trace rows:
    /// the tool or recipe that issued this recall (e.g. "memory_search",
    /// "recall_precise"). Recorded verbatim into `recall_trace.door` for
    /// external-origin requests. `nil` (the default) writes a NULL door —
    /// honest for callers with no door identity. Never derived from the
    /// query; no query text is ever stored (privacy ruling 2026-08-20).
    public let door: String?

    /// Composition identity for the reward-cycle trace rows: the caller's
    /// composition name where the caller knows one (a reduction
    /// composition such as "text", a shaped preset name). When nil the
    /// director records "<mode>/<scoring>" so every attributed trace row
    /// carries at least the lane-composition identity.
    public let composition: String?

    /// Optional per-call candidate-pool depth override.
    ///
    /// When non-nil this overrides BOTH the engine's computed default AND
    /// any `RecallShape.frontierK` the request carries — the precedence is:
    ///
    ///   request.frontierK > recallShape.frontierK > engine formula
    ///
    /// The value is clamped to `[RecallShape.frontierKFloor, RecallShape.frontierKCeiling]`
    /// (`[64, 256]`) so a call site cannot request an unbounded scan. A nil value
    /// falls through to the shape override (if any) or the engine's computed
    /// default `min(max(limit * 4, 64), 256)`.
    ///
    /// Use this to set the pool depth per-call without constructing a full
    /// `RecallShape` — for example, when a recipe drives the pool size from a
    /// runtime parameter but does not need to steer the lane weights.
    public let frontierK: Int?

    /// Optional anomalous-flag admission gate (§11.18 anomalous-flag recall
    /// prefilter).
    ///
    /// Applied BEFORE scoring at candidate admission in `RecallDirector`:
    /// - `nil`   — no filtering; all candidates admitted (default, back-compat).
    /// - `true`  — admit ONLY anomalous drawers (bit 26 set). Surfaces
    ///   low-cohesion outliers for review or triage workflows.
    /// - `false` — EXCLUDE anomalous drawers (bit 26 clear). Returns only
    ///   cohesive, room-typical candidates.
    ///
    /// The filter reads `RecallHit.drawer.isAnomalous` (bit 26 of
    /// `operationalBitmap`), which is populated by GeniusLocusKit's
    /// room-cohesion maintenance sweep. Drawers in rooms with fewer than 3
    /// members always have bit 26 clear (the sweep skips small rooms).
    ///
    /// A `nil` value produces byte-identical results to requests without
    /// this parameter — no performance cost when unused.
    public let anomalousFilter: Bool?

    /// Whether the step 5.8 sub-span dense refinement runs for this request.
    ///
    /// `.off` (the request default) leaves the dense column as the dense lane
    /// produced it. `.on` runs `CorpusContentEngine.scoreSubSpans` on the
    /// unionBest matrixAware pipeline when a corpus is registered and the
    /// request carries query text, and blends `max(dense, subSpanMaxCosine)`.
    /// Every internal caller sets this explicitly; see `GLKSubSpanScoring`.
    public let subSpanScoring: GLKSubSpanScoring

    /// The cross-encoder portion of the caller's recall strategy decision.
    ///
    /// `nil` (the default) and `.bypass` leave the final order as fused and
    /// produce byte-identical hits; `nil` also leaves
    /// `GLKRecallResult.crossEncoder` nil. `.apply` scores the cross column
    /// of the unionBest lane (`CrossEncoderStage`) over the pool the server's
    /// candidate pick takes, under the recall effort level's limits (each
    /// replaced by its manifest key), and lets the Ranker's `crossRerank`
    /// formula lead with the scored rows, or degrades with a reason when it
    /// cannot. The ARIA verb surface does not carry it
    /// yet; internal callers pass it explicitly.
    public let rerankDirective: RerankDirective?

    /// ADR-027 D3: the per-call override of the `chest_recall_diversity`
    /// estate preference. `true` makes the diversity rerank treat two
    /// candidates in one container as one topic for this call, `false`
    /// switches that off for this call, `nil` (the default) reads the
    /// preference. Set from ARIA's `chest_diversity` global modifier.
    public let chestDiversity: Bool?

    /// Create a recall request with explicit lane, scoring, and policy.
    ///
    /// All five behavioural parameters are required — there are no defaults.
    /// Omitting any of the first five arguments is a compile error, which is
    /// the enforcement mechanism: every caller must name its lane, scoring,
    /// limit, fallback, and origin.
    ///
    /// - Parameters:
    ///   - frame: LocusKit filter chain, hydration level, ordering, and limit.
    ///   - mode: Which recall lane to route through.
    ///   - scoring: Scoring strategy applied after lane recall.
    ///   - limit: Maximum hits to return.
    ///   - fallback: Behavior when the requested lane is unavailable.
    ///   - queryText: Optional free-text query for BM25 and vector lanes. Nil means
    ///     BM25 and vector lanes return empty candidate sets.
    ///   - traceLimit: Override for the reward-cycle trace write budget. When nil the
    ///     trace limit falls back to `limit`, but only for external requests on
    ///     non-frozen handles (B-10a). Set by PreciseRecall to decouple the coarse pool from
    ///     the reward-cycle write budget.
    ///   - origin: Whether the request originates externally (ARIA boundary) or
    ///     internally (system process). Only the ARIA_MCP boundary passes `.external`
    ///     (B-10a enforcement); all other callers pass `.internal`.
    ///   - recallShape: Optional signed per-lane fusion steering. Nil means uniform
    ///     positive weights. See `RecallShape` for the signed-weight semantics
    ///     and lane-key scheme.
    ///   - door: Trace-row door identity (tool/recipe name) for external-origin
    ///     requests; nil writes a NULL door.
    ///   - composition: Trace-row composition identity where the caller knows
    ///     one; nil lets the director record "<mode>/<scoring>".
    ///   - frontierK: Optional per-call candidate-pool depth override, clamped
    ///     to `[RecallShape.frontierKFloor, RecallShape.frontierKCeiling]`.
    ///     Takes precedence over `recallShape.frontierK` and the engine default.
    ///     Nil (the default) defers to the shape override or the engine formula.
    ///   - anomalousFilter: Optional anomalous-flag admission gate (§11.18).
    ///     `nil` = no filter (byte-identical to omitting the parameter); `true` =
    ///     anomalous only; `false` = exclude anomalous. Applied BEFORE scoring.
    ///   - subSpanScoring: Whether step 5.8 sub-span dense refinement runs.
    ///     `.off` (the default) skips the step; `.on` runs it on the unionBest
    ///     matrixAware pipeline when a corpus is registered and query text is
    ///     present. Internal callers state the value; the ARIA surface does not
    ///     expose it.
    ///   - rerankDirective: The cross-encoder directive. `nil` (the default)
    ///     is bypass with no report; `.apply` runs the stage.
    ///   - chestDiversity: The per-call chest diversity override. `nil` (the
    ///     default) reads the estate preference.
    public init(
        frame: LocusKit.RecallFrame,
        mode: GLKRecallMode,
        scoring: GLKRecallScoring,
        limit: Int,
        fallback: RecallFallbackPolicy,
        queryText: String? = nil,
        traceLimit: Int? = nil,
        origin: RecallOrigin,
        recallShape: RecallShape? = nil,
        door: String? = nil,
        composition: String? = nil,
        frontierK: Int? = nil,
        anomalousFilter: Bool? = nil,
        subSpanScoring: GLKSubSpanScoring = .off,
        rerankDirective: RerankDirective? = nil,
        chestDiversity: Bool? = nil
    ) {
        self.frame = frame
        self.mode = mode
        self.scoring = scoring
        self.limit = limit
        self.fallback = fallback
        self.queryText = queryText
        self.traceLimit = traceLimit
        self.origin = origin
        self.recallShape = recallShape
        self.door = door
        self.composition = composition
        self.frontierK = frontierK
        self.anomalousFilter = anomalousFilter
        self.subSpanScoring = subSpanScoring
        self.rerankDirective = rerankDirective
        self.chestDiversity = chestDiversity
    }
}
