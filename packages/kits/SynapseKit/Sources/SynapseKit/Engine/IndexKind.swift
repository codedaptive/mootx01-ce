import Foundation

// MARK: - IndexKind

/// Identifies which implementation backs a DenseIndex.
///
/// Consumers that need to gate behaviour on the implementation type
/// (e.g. test code that picks brute-force as the oracle) use this
/// tag rather than type-casting, keeping the seam nominal.
public enum IndexKind: String, Sendable, Equatable {
    /// BruteForceIndex: kernel scan over ResidentVectorArray.
    /// The binary-lane conformance oracle. Always available.
    case bruteForce = "brute_force"

    /// MIHIndex: Multi-Index Hashing, exact Hamming KNN, sub-linear.
    /// Binary lane only. Gated against bruteForce for correctness.
    case mih = "mih"
}
