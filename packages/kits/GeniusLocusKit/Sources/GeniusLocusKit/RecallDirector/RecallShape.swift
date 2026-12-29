// Over 150 lines: the type doc, stored properties, CodingKeys and both inits stay on the primary declaration (Codable synthesis, no implicit memberwise init).
/// A SIGNED, per-lane steering vector for the RecallDirector's RRF fusion.
///
/// `RecallShape` makes the otherwise-uniform reciprocal-rank fusion STEERABLE
/// without changing the fusion algorithm itself. It carries
/// a signed weight per fusion lane: a lane's reciprocal-rank mass is multiplied by
/// its weight before the per-id sum, so a recipe can forward, exclude, or suppress
/// individual signals. It is the ENGINE-level knob; named presets (the "shapes" a
/// recipe selects by name) are a separate layer built on top of this type.
///
/// ## Lane-key scheme
///
/// Weights are keyed by a STABLE lane identifier string. This is the COMPLETE
/// steerable surface — the keys the optimizer and the preset roster target.
/// It spans the retrieval lanes AND the matrix/graph/preference scoring columns:
///
///   Retrieval lanes (steer the RRF fusion in hybrid/corpusOnly AND the
///   weighted columns in unionBest):
///   - `"locus"`   — the LocusKit bitmap lane.
///   - `"bm25"`    — the CorpusKit BM25 keyword lane.
///   - `"hamming"` — the 256-bit SimHash-Hamming vector lane.
///   - `"dense"`   — the aggregate dense float column in the unionBest weighted
///     score (the per-signal `dense:<modelID>` keys below steer the dense
///     consensus fold that BUILDS that column).
///   - `"dense:<modelID>"` — spelled with the ACTIVE span encoder's registry
///     model id (`DenseSignal.encoder`, `"dense:minilm-l6-v2-w60"` for the
///     floor model). The span column is an atomic column of the recall rows
///     and no Ranker formula reads this key; the key is a stable name for the
///     encoder. A held whole-record provider's id (e.g.
///     `"dense:random-indexing-v1"`) steers that provider's per-signal float
///     lane in the unionBest consensus fold.
///
///   Matrix/graph/preference columns (steer ONLY the unionBest `.matrixAware`
///   weighted score — the matrix columns are inactive under `.raw`/`.rrf`, so
///   these keys are a no-op there):
///   - `"fieldFit"`     — the FDC field-fit column.
///   - `"coOccurrence"` — the MatrixTier co-occurrence column.
///   - `"temporal"`     — the MatrixTier temporal-relevance column.
///   - `"graph"`        — the connection-graph column.
///   - `"preference"`   — the learned-preference column.
///
///   Column-budget keys, namespace `signal:` (steer ONLY the unionBest
///   `.matrixAware` weighted score). Where the per-lane keys above SCALE a
///   column's term, a `signal:*` key at 0 EXCLUDES the whole column and
///   REDISTRIBUTES its `RecallWeights` budget over the remaining columns, so
///   an excluded column never stands as a zero term that inflates the fixed
///   agreement and pinned bonuses. `1.0`/absent is neutral, `<0` suppresses,
///   other positive values scale (no redistribution). See `RecallSignalBudget`:
///   - `"signal:locus"`, `"signal:bm25"`, `"signal:vector"` (Hamming + dense),
///     `"signal:span"` (the span column), `"signal:cross"` (the cross column),
///     `"signal:fieldFit"`, `"signal:matrix"` (coOccurrence + temporal),
///     `"signal:graph"`, `"signal:preference"`, `"signal:agreement"` (the
///     fixed signal-agreement bonus; it has no budget slice to redistribute).
///   - `"signal:encoder"` — the span column switch (sheet §8): `0` leaves the
///     column unscored (the `no_encoder` ablation); it has no budget slice.
///   - `"signal:facts"` — the `facts.vectors` recall signal's stage switch; no
///     budget slice. No recall stage reads it yet: its consumer is the recall
///     signal registry, which is not built.
///
/// A lane whose key is ABSENT from `laneWeights` uses `defaultWeight(for:)`:
/// `1.0` (forward at full strength) for every key except `"signal:vector"`,
/// whose default is `0` — the whole-record vector column (Hamming + dense)
/// leaves the fused score unless a shape asks for it by setting the key
/// (by design, the span column carries the semantic
/// signal, as an atomic column the Ranker's formulas read). So an empty
/// map, a `nil` shape and the `no_vector` preset fuse identically.
///
/// ## Signed-weight semantics
///
/// For lane `L` with weight `w_L`, the fused score is
/// `fused(id) = Σ_L w_L · 1/(k + rank_L(id) + 1)`:
///
///   - `w > 0` — FORWARD. The lane votes; larger `w` amplifies its rank mass.
///     `w == 1.0` is the neutral default (unchanged from uniform fusion).
///   - `w == 0` — EXCLUDE. The lane contributes nothing; its votes are dropped
///     as if the lane had not run. (Distinct from the lane being dark: the lane
///     still runs and its candidates still appear if ANOTHER lane surfaces them.)
///   - `w < 0`  — SUPPRESS. The lane SUBTRACTS its rank mass: a candidate the lane
///     ranks HIGH is DEMOTED. This is demotion of an existing-lane signal, NOT
///     anti-similarity retrieval (which changes which candidates the store
///     returns). The two are deliberately distinct.
///
/// ## Anti-similarity (`antiSimilarLanes`)
///
/// A DENSE lane key (`"dense:<modelID>"`) listed in `antiSimilarLanes` flips
/// that lane's OBJECTIVE from nearest to FARTHEST: the lane queries the store
/// for the most DISSIMILAR sources ("find things UNLIKE this") via CorpusKit's
/// `floatFarthestPerSignal`, and those dissimilar candidates become the lane's
/// voters in the same RRF/consensus fold. This is DISTINCT from a negative
/// weight:
///
///   - Anti-similarity (this set) changes WHICH candidates the store returns —
///     the farthest, not the nearest. The lane then FORWARDS the dissimilar set.
///   - A negative weight (`laneWeights[key] < 0`) keeps the NEAREST candidates
///     and SUBTRACTS their rank mass — demoting the similar.
///
/// The two compose: a lane can be anti-similar AND weighted (forward the
/// dissimilar at any strength, or even suppress the dissimilar). An empty set
/// ⇒ every lane nearest ⇒ byte-identical to uniform fusion (the back-compat
/// contract, proven by test). Only `"dense:<modelID>"` keys are honoured; other
/// lane keys (locus/bm25/hamming) have no farthest variant and are ignored.
///
/// ## frontierK override
///
/// `frontierK` optionally widens or narrows the candidate pool depth each lane
/// retrieves before fusion (the RecallDirector's default is
/// `min(max(limit * 4, 64), 256)`). `nil` keeps the computed default. A larger
/// pool lets suppression/exclusion reshape a deeper frontier; a smaller pool
/// tightens the candidate set. The override is clamped to the same `[64, 256]`
/// envelope so a recipe cannot request an unbounded scan.
public struct RecallShape: Sendable, Codable, Equatable {
    /// Signed per-lane weights keyed by the stable lane identifier (see the
    /// lane-key scheme above). A missing key defaults to `1.0`. `0` excludes a
    /// lane; a negative value suppresses (demotes) the lane's high-ranked
    /// candidates.
    public let laneWeights: [String: Float]

    /// Dense lane keys (`"dense:<modelID>"`) whose objective is FARTHEST rather
    /// than nearest — anti-similarity retrieval. A lane in this set queries the
    /// store for the most DISSIMILAR sources and forwards them. Empty ⇒ every
    /// lane nearest ⇒ byte-identical to uniform fusion. Distinct from a negative
    /// weight (which demotes the NEAREST); the two compose. See the type-level
    /// "Anti-similarity" note.
    public let antiSimilarLanes: Set<String>

    /// Optional candidate-pool depth override. `nil` keeps the RecallDirector's
    /// computed default `min(max(limit * 4, 64), 256)`. When set, the value is
    /// clamped to the same `[64, 256]` envelope (see `effectiveFrontierK`).
    public let frontierK: Int?

    /// Binary-lane metric selector: `"hamming"` (default) or `"jaccard"`.
    /// Jaccard scores set OVERLAP over set UNION of the 256-bit fingerprints
    /// (a length-normalized alternative to Hamming's symmetric-difference
    /// count) and always serves from the brute-force engine. Unknown values
    /// read as `"hamming"`: a shape must degrade, never fail. Codable-additive:
    /// a payload without this key decodes with the default.
    public let binaryMetric: String

    /// Float-lane metric selector: `"cosine"` (default), `"l2"`, or `"dot"`.
    ///
    /// Selects the distance function used by the dense float embedding lane
    /// (Lane D: `FloatBruteForceIndex` / `HNSW`). All three metrics are
    /// implemented in `FloatBruteForceIndex` and produce well-formed rankings:
    ///
    /// - `"cosine"` — cosine distance `1 − cos(a,b)`. Scale-invariant; the
    ///   default when the key is absent.
    /// - `"l2"` — Euclidean L2 distance `√Σ(aᵢ−bᵢ)²`. Useful when
    ///   absolute magnitude differences matter. Results comparable to
    ///   cosine when vectors are unit-normalised.
    /// - `"dot"` — Negative dot product `−Σ(aᵢbᵢ)`. Maximises inner
    ///   product; useful for embeddings trained with a dot-product
    ///   objective (e.g. some MRL/JM variants).
    ///
    /// Unknown values degrade to `"cosine"`: a shape must degrade, never fail.
    /// Codable-additive: a payload without this key decodes with the
    /// `"cosine"` default.
    ///
    /// ONLY the float lane is affected; the binary lane keeps `binaryMetric`.
    public let floatMetric: String

    /// Matrix-signal weighting selector: "counts" (default — the canonical
    /// Int64 count matrices) or "decayed" (the §8.13 exp-decayed projections
    /// computed each maintenance pass). Unknown values degrade to counts
    /// (shape contract). The default never reads the decayed maps.
    public let matrixWeighting: String

    /// The Ranker formula this shape selects (`RecallFormula` raw value), or
    /// `nil` to let the estate manifest (`recall_formula`, with a per-wing
    /// `recall_formula.<wing>` override) and then the scoring strategy decide.
    /// The shape is the doorway to the calculation: the formula is the
    /// calculation. An unknown name degrades to `nil` (shape contract: a shape
    /// degrades, never fails). Codable-additive.
    public let formula: String?

    /// Parameter overrides for the selected formula (`RecallFormula
    /// .defaultParameters` names the keys). Applied over the manifest's
    /// `recall_formula_params` table, which is applied over the defaults.
    /// Codable-additive; empty by default.
    public let formulaParameters: [String: Float]

    /// The inclusive lower bound for any `frontierK` override. Mirrors the
    /// RecallDirector's `frontierK` floor so a shape cannot request a pool
    /// narrower than the engine's own minimum.
    public static let frontierKFloor = 64
    /// The inclusive upper bound for any `frontierK` override. Mirrors the
    /// RecallDirector's `frontierK` ceiling so a shape cannot request an
    /// unbounded scan.
    public static let frontierKCeiling = 256

    private enum CodingKeys: String, CodingKey {
        case laneWeights, antiSimilarLanes, frontierK, binaryMetric, floatMetric, matrixWeighting
        case formula, formulaParameters
    }

    /// Custom decode so a payload missing any additive field decodes with that
    /// field's default instead of failing on the missing key.
    ///
    /// Fields are decoded in document order, each with a `decodeIfPresent`
    /// fallback to the stated default. Never use `decode(_:forKey:)` here: it
    /// throws on a missing key and breaks the additive contract.
    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        self.laneWeights = try c.decodeIfPresent([String: Float].self, forKey: .laneWeights) ?? [:]
        self.antiSimilarLanes = try c.decodeIfPresent(Set<String>.self, forKey: .antiSimilarLanes) ?? []
        self.frontierK = try c.decodeIfPresent(Int.self, forKey: .frontierK)
        self.binaryMetric = try c.decodeIfPresent(String.self, forKey: .binaryMetric) ?? "hamming"
        self.floatMetric = try c.decodeIfPresent(String.self, forKey: .floatMetric) ?? "cosine"
        self.matrixWeighting = try c.decodeIfPresent(String.self, forKey: .matrixWeighting) ?? "counts"
        self.formula = try c.decodeIfPresent(String.self, forKey: .formula)
        self.formulaParameters = try c.decodeIfPresent([String: Float].self, forKey: .formulaParameters) ?? [:]
    }

    /// Create a recall shape.
    ///
    /// - Parameters:
    ///   - laneWeights: signed per-lane weights keyed by stable lane id. Defaults
    ///     to empty (every lane at weight `1.0`, uniform fusion).
    ///   - antiSimilarLanes: dense lane keys (`"dense:<modelID>"`) that invert
    ///     their objective to FARTHEST (anti-similarity). Defaults to empty
    ///     (every lane nearest). Distinct from a negative weight; the two compose.
    ///   - frontierK: optional candidate-pool depth override, clamped to
    ///     `[frontierKFloor, frontierKCeiling]` when read via `effectiveFrontierK`.
    ///     Defaults to `nil` (the engine's computed default).
    public init(
        laneWeights: [String: Float] = [:],
        antiSimilarLanes: Set<String> = [],
        frontierK: Int? = nil,
        binaryMetric: String = "hamming",
        floatMetric: String = "cosine",
        matrixWeighting: String = "counts",
        formula: String? = nil,
        formulaParameters: [String: Float] = [:]
    ) {
        self.laneWeights = laneWeights
        self.antiSimilarLanes = antiSimilarLanes
        self.binaryMetric = binaryMetric
        self.floatMetric = floatMetric
        self.frontierK = frontierK
        self.matrixWeighting = matrixWeighting
        self.formula = formula
        self.formulaParameters = formulaParameters
    }
}
