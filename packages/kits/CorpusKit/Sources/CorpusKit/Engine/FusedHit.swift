// FusedHit.swift
//
// Weighted RRF fusion result. Additive-only: a new field has a default value in
// every initialiser, so existing call sites do not break. Fields are added in
// this file, never locally in a consuming lane.
//
// FusedHit.perLane uses LaneTag string values as keys.

import Foundation

// MARK: - FusedHit

/// One result from weighted RRF fusion across N lanes.
///
/// fusedScore is the generalized RRF score:
///   fusedScore(item) = Σ_lane weights[lane] · 1/(rrfK + rank_lane(item))
///
/// perLane carries the raw per-lane scores (Hamming distance / cosine /
/// BM25 impact) for all lanes that produced a hit for this item. Lanes
/// that did not produce a hit for this item are absent from perLane.
/// `HybridRecall` already reads `FusedHit.perLane` and forwards
/// `.binaryDense`/`.sparse` raw scores into `ScoredChunk.vectorScore`
/// and `keywordScore`.
/// (arch spec §5.2, DENSE_FIRST_SELECTION_SCOPE_v0.1)
///
/// Result order: (fusedScore DESC, itemID ASC) — total order via the
/// universal tie-break rule (retrieval algorithms reference §0.3).
///
/// Thread-safety: value type, Sendable.
public struct FusedHit: Sendable, Equatable {

    /// Item identifier of this result.
    public let itemID: String

    /// Weighted RRF fusion score. Higher = more relevant.
    public let fusedScore: Float

    /// Per-lane raw scores, keyed by lane. Values are in each lane's
    /// natural unit:
    ///   - .binaryDense: Hamming distance (Int cast to Float; lower=better)
    ///   - .floatDense: cosine/L2/dot Float (sign depends on metric)
    ///   - .sparse: normalised impact Float (higher=better)
    ///   - .lateInteraction: MaxSim integer score (higher=better)
    ///
    /// Absent key means this item did not appear in that lane's results.
    ///
    /// Per-lane scores are kept here so dense-first selection can use them without
    /// recomputing from scratch.
    public let perLane: [LaneTag: Float]

    /// Designated initialiser.
    ///
    /// New fields must have defaults.
    public init(
        itemID: String,
        fusedScore: Float,
        perLane: [LaneTag: Float] = [:]
    ) {
        self.itemID = itemID
        self.fusedScore = fusedScore
        self.perLane = perLane
    }
}
