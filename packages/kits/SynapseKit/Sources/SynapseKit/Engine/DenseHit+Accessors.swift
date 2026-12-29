import Foundation

extension DenseHit {
    // MARK: - Typed accessors

    /// Hamming distance as Int. Valid when metric == .hamming.
    ///
    /// Returns the rawDistance value directly; the cast is safe
    /// because Hamming distances are always in 0…256.
    public var hammingDistance: Int { Int(rawDistance) }

    /// Jaccard distance as Double. Valid when metric == .jaccard.
    ///
    /// Decodes rawDistance with `decodeFloatDistance` when the metric is
    /// Jaccard and widens the result to Double.
    /// Returns nil if the metric is not Jaccard — use this to guard
    /// at the call site rather than force-casting.
    ///
    /// Produced by `BruteForceIndex` for `.binary(.jaccard)` searches.
    public var jaccardDistance: Double? {
        guard case .binary(.jaccard) = metric else { return nil }
        return Double(DenseHit.decodeFloatDistance(rawDistance))
    }

    /// Float distance. Valid when metric is a float-lane metric.
    ///
    /// Decodes rawDistance exactly with `decodeFloatDistance`. Returns nil
    /// if the metric is not a float metric. Read by VectorStore's float
    /// nearest and farthest paths.
    public var floatDistance: Float? {
        guard case .float = metric else { return nil }
        return DenseHit.decodeFloatDistance(rawDistance)
    }
}
