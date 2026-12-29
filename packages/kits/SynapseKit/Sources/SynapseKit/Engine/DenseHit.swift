// DenseHit.swift
//
// Result carriers for the dense and fusion lanes.
//
// The result types:
//   DenseHit  — one result from a dense (binary or float) search (this file,
//               DenseHit+FloatEncoding.swift, DenseHit+Accessors.swift).
//   LaneTag   — identifies which retrieval lane produced a score (LaneTag.swift).
//
// SparseHit and FusedHit live in CorpusKit/Engine/SparseTypes and are
// NOT defined in this file.
//
// Additive-only rule (arch spec §2.4): downstream lanes must NOT add stored
// properties to these types without a spec update. New fields get default
// values so existing memberwise initialisers do not break.
//
// DenseHit.rawDistance carries the raw per-lane score upward: the Hamming
// distance for the binary lane, or the float distance for the float lane.
// DenseHit is the per-lane score carrier; RecallHit widening adds per-lane
// scores alongside it.

import Foundation

// MARK: - DenseHit

/// One result from a dense (binary or float) index search.
///
/// rawDistance is one Int32 for every lane, and integer order on it is
/// distance order:
/// - Hamming: integer in 0…256 (nearer = smaller).
/// - Jaccard: the Jaccard DISTANCE in [0,1], through the float-lane
///   encoding. Read it back with `jaccardDistance`.
/// - Cosine / L2 / dot: the Float distance (dot is negated, so it can be
///   negative) in order-preserving integer form (`encodeFloatDistance`).
///   The encoding is lossless; read it back with `floatDistance`.
///
/// The engines return [DenseHit] nearer first, ordered by the metric's
/// distance, with ties broken by vecHash (FNV-1a of the payload bytes) and
/// then the full key, both ascending — the universal tie-break rule
/// (SPEC B-6).
///
/// Thread-safety: value type, Sendable.
public struct DenseHit: Sendable, Equatable {

    // MARK: - Stored fields

    /// Which record produced this hit.
    public let key: VectorRecordKey

    /// Raw distance in the metric's natural unit.
    ///
    /// Representation by metric:
    /// - Hamming: the integer distance cast to Int32 (range 0…256).
    ///   Stored as Int32 to avoid signed/unsigned confusion at call sites.
    ///   Always non-negative.
    /// - Jaccard: `encodeFloatDistance` of the Jaccard distance in [0,1]
    ///   (the float-lane encoding). `BruteForceIndex` serves `.binary(.jaccard)`.
    /// - Float cosine / L2 / dot: `encodeFloatDistance` of the Float
    ///   distance. Use floatDistance to read it back.
    ///
    /// For binary lane consumers that only use Hamming, `rawDistance`
    /// IS the Hamming distance and can be used directly.
    public let rawDistance: Int32

    /// The metric that produced rawDistance.
    public let metric: DenseMetric

    // MARK: - Initialisers

    /// General initialiser.
    ///
    /// Additive-only: new fields must supply a default value here so
    /// callers that use the current memberwise init do not need to change.
    public init(key: VectorRecordKey, rawDistance: Int32, metric: DenseMetric) {
        self.key = key
        self.rawDistance = rawDistance
        self.metric = metric
    }

    /// Convenience: Jaccard hit. Stores the distance through
    /// `encodeFloatDistance` — Float precision is exact enough for a [0,1]
    /// ratio of small integers and keeps the Int32 wire shape (additive-only
    /// rule).
    public init(key: VectorRecordKey, jaccardDistance: Double) {
        self.key = key
        self.rawDistance = DenseHit.encodeFloatDistance(Float(jaccardDistance))
        self.metric = .binary(.jaccard)
    }

    /// Convenience: float-lane hit. Stores `distance` through
    /// `encodeFloatDistance`.
    ///
    /// - Parameters:
    ///   - key: the record key of the match.
    ///   - floatDistance: the metric's distance (cosine / L2 / negated dot).
    ///   - metric: the float metric that produced it.
    public init(key: VectorRecordKey, floatDistance: Float, metric: DenseMetric) {
        self.key = key
        self.rawDistance = DenseHit.encodeFloatDistance(floatDistance)
        self.metric = metric
    }

    /// Convenience: Hamming hit.
    ///
    /// - Parameters:
    ///   - key: the record key of the match.
    ///   - hammingDistance: integer in 0…256.
    public init(key: VectorRecordKey, hammingDistance: Int) {
        self.key = key
        self.rawDistance = Int32(hammingDistance)
        self.metric = .hamming
    }
}
