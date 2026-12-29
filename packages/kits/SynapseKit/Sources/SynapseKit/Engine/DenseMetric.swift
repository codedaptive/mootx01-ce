// DenseMetric.swift
//
// Metric enumeration for the dense engine seam.
//
// The DenseMetric umbrella wraps both the
// binary-lane metrics (Hamming, Jaccard) and the float-lane metrics
// (cosine, l2, dot — SynapseKit's FloatMetric). Both metric families
// are owned by SynapseKit: dense-embedding distance is a SynapseKit
// concern.
//
// Design rationale: the engine seam (DenseIndex.search) takes one
// parameter of type DenseMetric. Binary and float metrics live in one
// enum so no dispatch site needs to know which lane it is routing to.
//
// Determinism boundary (arch spec §6):
// - .binary(.hamming): bit-identical four-way (I-7, SubstrateKernel).
// - .binary(.jaccard): bit-identical numerator + denominator (kernel
//   AND/OR/popcount), then one IEEE-754 double division — see note.
// - .float(_): reproducible-within-config; NOT four-way bit-identical.
//   This is a documented property of float math, not a bug.
//
// Jaccard determinism note: Jaccard(a,b) = popcount(a AND b) /
// popcount(a OR b). Both popcount terms are computed by SubstrateKernel
// (four-way gated). The final division is IEEE-754 double. Two
// platforms that produce identical integer numerator and denominator
// will produce identical doubles for this division (IEEE-754 mandates
// exact rounding for the basic operations: +, -, *, /). The determinism
// boundary is therefore "bit-identical numerator/denominator (kernel) +
// identical IEEE-754 division" — identical across all conformant
// IEEE-754 implementations on the targeted platforms.

// MARK: - DenseMetric umbrella

/// Unified metric type for the dense engine seam (DenseIndex.search).
///
/// The `.binary` case wraps BinaryMetric; the `.float` case wraps
/// SynapseKit's own FloatMetric (cosine, l2, dot).
public enum DenseMetric: Sendable, Equatable, Hashable {
    /// Binary-lane metric. Integer arithmetic, four-way determinism.
    case binary(BinaryMetric)
    /// Float-lane metric (FloatMetric: cosine, l2, dot).
    /// Reproducible-within-config; NOT four-way bit-identical.
    case float(FloatMetric)

    // MARK: - Convenience accessors

    /// Shorthand: .binary(.hamming)
    public static let hamming: DenseMetric = .binary(.hamming)

    /// Shorthand: .binary(.jaccard)
    public static let jaccard: DenseMetric = .binary(.jaccard)

    /// Shorthand: .float(.cosine)
    public static let cosine: DenseMetric = .float(.cosine)

    /// Shorthand: .float(.l2)
    public static let l2: DenseMetric = .float(.l2)

    /// Shorthand: .float(.dot)
    public static let dot: DenseMetric = .float(.dot)

    // MARK: - Lane checks

    /// True for binary-lane metrics (integer arithmetic, four-way gate).
    public var isBinary: Bool {
        if case .binary = self { return true }
        return false
    }

    /// True for float-lane metrics (reproducible-within-config).
    public var isFloat: Bool {
        if case .float = self { return true }
        return false
    }
}
