// MARK: - Binary metrics

/// Metrics defined over 256-bit binary (Engram / Fingerprint256) vectors.
///
/// All arithmetic on these metrics is integer-only (§0.2 of the
/// retrieval algorithms reference). Hamming distances are integers in
/// 0…256, carried as Int32 in `DenseHit.rawDistance`. Jaccard's final
/// division is Double but the
/// operands are integer — see the Jaccard determinism note in
/// DenseMetric.swift.
public enum BinaryMetric: Sendable, Equatable, Hashable {
    /// Hamming distance: popcount(a XOR b). Integer in [0, 256].
    /// Computed ONLY by SubstrateKernel.hammingTopK / hammingDistance
    /// — the engine never reimplements it (arch spec §3.1, §3.4).
    case hamming

    /// Jaccard similarity / distance over 256-bit vectors.
    ///
    ///   similarity = popcount(a AND b) / popcount(a OR b)
    ///   distance   = 1 - similarity
    ///
    /// Both popcount terms are SubstrateKernel ops. The division is
    /// Double (IEEE-754 exactly rounded). An empty union has similarity
    /// 0.0 and distance 1, since it carries no evidence of a match.
    case jaccard
}
