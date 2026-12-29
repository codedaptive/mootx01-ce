// Over 150 lines: the stored column layout and its init cannot be separated.

import LocusKit

/// Packed parallel-array union buffer for multi-lane recall candidates.
///
/// Capacity is fixed at init — never reallocates after construction. All
/// score columns are stored as parallel Float arrays indexed by the same
/// position. Lane membership is tracked in a UInt16 bitset (`sourceMask`).
/// The bitset covers only the five primary candidate-supply lanes, defined by
/// the static `bit*` constants on this type — not all `RecallEvidencePath`
/// cases by ordinal (matrix, graph, and preference signals are scoring columns,
/// not candidate lanes, and have no `sourceMask` bit):
///   - bit 0 (`bitLocusBitmap`): locusBitmap
///   - bit 1 (`bitLocusGraph`): locusGraph
///   - bit 2 (`bitCorpusBM25`): corpusBM25
///   - bit 3 (`bitVectorHamming`): vectorHamming
///   - bit 4 (`bitVectorDense`): vectorDense
///
/// `merge` provides O(1) deduplication via `idToIndex`: if the ID is
/// already in the buffer, the source bit is unioned and per-column scores
/// are replaced by the maximum of the existing and incoming value. If the
/// ID is new, it is appended to the next free slot. Callers size the buffer
/// to the exact number of distinct ids they will merge (the unionBest fetch
/// sizes it from `RecallPoolAdmission.admittedCount`), so a merge never meets
/// a full buffer; the capacity check in `merge` is a bound, not a filter.
///
/// `normalizeFinals` min-max scales each score column to [0, 1] across
/// all populated slots before the MMR pass. Columns where all values are
/// equal are set to 0.5 (no information to order by).
struct RecallCandidateBuffer {
    /// Drawer row IDs in insertion order.
    var ids: [String]
    /// Per-slot lane membership bitset. Bit ordinals match RecallEvidencePath case order.
    var sourceMask: [UInt16]
    /// Locus-lane score for each slot.
    var locus: [Float]
    /// BM25 keyword score for each slot.
    var bm25: [Float]
    /// Vector similarity score for each slot.
    var vector: [Float]
    /// Matrix field-fit score for each slot: the correlation mass of the field
    /// values the slot shares with the query anchor. Populated by RecallDirector
    /// step 5.6 when scoring is `.matrixAware` and a MatrixTier is registered.
    /// 0.0 when scoring is `.raw` / `.rrf`, or no MatrixTier is registered.
    var fieldFit: [Float]
    /// Matrix co-occurrence score for each slot. Populated by RecallDirector
    /// step 5.6: O[queryCoord, candidateCoord] summed and normalised by liveRowCount.
    /// 0.0 when scoring is `.raw` / `.rrf`, or no MatrixTier is registered.
    var coOccurrence: [Float]
    /// Matrix temporal-decay score for each slot. Populated by RecallDirector
    /// step 5.6: T[source, target, lag] summed over active lag buckets and
    /// normalised by liveRowCount. 0.0 without a MatrixTier or under `.raw`/`.rrf`.
    var temporal: [Float]
    /// Graph coherence score for each slot. Populated by RecallDirector step 5.7
    /// via `GraphCache.graphScore(for:)`. 0.0 when no GraphCache is registered for
    /// the estate (correct for a fresh estate with no priors).
    var graph: [Float]
    /// Learned-preference score for each slot. Populated by RecallDirector step 5.7
    /// via `PreferenceStore.preferenceScore(for:)`. 0.0 when no PreferenceStore is
    /// registered for the estate (correct for a fresh estate with no priors).
    var preference: [Float]
    /// Dense-float cosine-similarity score for each slot (Lane D), in [0, 1].
    /// Populated by the dense float lane; 0 for slots it did not contribute.
    var dense: [Float]
    /// Combined final score, used as the MMR relevance signal after normalizeFinals.
    var final: [Float]
    /// Arctic span cosine for each slot: the best `Σ u_i × q_i × scale` over
    /// the slot's stored int8 span rows against the query vector (the span
    /// encoder's own similarity, contract sheet §4). RAW, never min-max
    /// normalised here: a formula transforms it as it sees fit
    /// (`RecallRanker.normalised` for a [0, 1] view). `.nan` = not scored (no
    /// encoder registered, no query text, or the slot has no span rows under
    /// the active model); the log writes `null` for it, never 0.
    var span: [Float]
    /// MiniLM cross-encoder logit for each slot: the best pair-classifier
    /// logit over the slot's spans against the query. RAW; `.nan` = not
    /// scored (the stage did not run, or the slot lay beyond the manifest
    /// pool bound). See `span` for the log convention.
    var cross: [Float]
    /// Each lane's 1-based rank for each slot, keyed by `laneRankKeys`; 0 when
    /// the lane did not list the slot. Filled by the director after the lane
    /// lists are sorted and capped, before the merge, from the same positions
    /// `GLKRecallResult.laneRanks` reports. The `rrf`, `rankConsensus` and
    /// rank-utility formulas (`logAgreement`, `softOr`, `softAnd`, `evidence`)
    /// read these; the log carries them.
    var laneRank: [String: [Int]]
    #if MOOTX01_DEVELOPER
    /// Developer mode: every column step 6 min-max scales, as it stood
    /// before `normalizeFinals` ran, keyed by the signal log's column names
    /// (`magnitudeKeys`), for the log's `magnitudes` object. Empty until
    /// step 6 runs (the hybrid and corpus-only rows never do).
    var magnitudes: [String: [Float]] = [:]
    /// The `magnitudes` keys in the order the log prints them.
    static let magnitudeKeys: [String] = ["locus", "bm25", "vector", "dense", "fieldFit", "coOccurrence",
                                          "temporal", "graph", "preference", "final"]
    #endif
    /// Raw integer Hamming distance (0…256) for each slot that came from the
    /// vector lane, or `RecallScoreVector.noHammingDistance` (-1) for slots
    /// that did not. Carried verbatim from `VectorMatch.distance` so the dense
    /// signal survives the union merge; never normalised (it is not a score
    /// column — `normalizeFinals` deliberately leaves it untouched).
    var hammingDistance: [Int]
    /// O(1) lookup from drawer ID to slot index.
    var idToIndex: [String: Int]
    /// Number of slots populated so far. Always ≤ capacity.
    var count: Int

    /// Fixed capacity chosen at init: the number of distinct ids the caller
    /// will merge.
    let capacity: Int

    /// Source bit ordinals, matching RecallEvidencePath case declaration order.
    static let bitLocusBitmap: UInt16   = 1 << 0
    static let bitLocusGraph: UInt16    = 1 << 1
    static let bitCorpusBM25: UInt16    = 1 << 2
    static let bitVectorHamming: UInt16 = 1 << 3
    static let bitVectorDense: UInt16   = 1 << 4
    /// The lane keys `laneRank` may carry, in the fixed order every formula
    /// and the log walk them.
    /// `span` and `cross` are the encoder lanes' positions over the buffer
    /// (cosine descending / logit descending); the five others are the
    /// candidate-supply lanes' positions in their capped lists.
    static let laneRankKeys: [String] = ["locus", "graph", "bm25", "hamming", "dense", "span", "cross"]

    /// Initialise a buffer with fixed `capacity`. No reallocation occurs after this call.
    ///
    /// - Parameter capacity: Maximum number of distinct candidates the buffer can hold.
    init(capacity: Int) {
        self.capacity = capacity
        self.count = 0
        self.ids          = Array(repeating: "", count: capacity)
        self.sourceMask   = Array(repeating: 0, count: capacity)
        self.locus        = Array(repeating: 0, count: capacity)
        self.bm25         = Array(repeating: 0, count: capacity)
        self.vector       = Array(repeating: 0, count: capacity)
        self.fieldFit     = Array(repeating: 0, count: capacity)
        self.coOccurrence = Array(repeating: 0, count: capacity)
        self.temporal     = Array(repeating: 0, count: capacity)
        self.graph        = Array(repeating: 0, count: capacity)
        self.preference   = Array(repeating: 0, count: capacity)
        self.dense        = Array(repeating: 0, count: capacity)
        self.final        = Array(repeating: 0, count: capacity)
        // The encoder columns start "not scored"; the director's span and
        // cross stages fill them per slot after the merge.
        self.span         = Array(repeating: Float.nan, count: capacity)
        self.cross        = Array(repeating: Float.nan, count: capacity)
        self.laneRank     = [:]
        // Initialise to the sentinel: a slot only acquires a real distance when a
        // vector-lane hit merges into it. Non-vector slots keep the sentinel.
        self.hammingDistance = Array(repeating: RecallScoreVector.noHammingDistance, count: capacity)
        self.idToIndex    = [:]
        idToIndex.reserveCapacity(capacity)
    }
}
