// SVDResult.swift
//
// Part of the deterministic one-sided Jacobi SVD; the overview is in JacobiSVD.swift.

import Foundation
import SubstrateKernel

// MARK: - Result type

/// Result of a JacobiSVD decomposition: A ≈ U · diag(singularValues) · Vᵀ.
///
/// All three components are row-major Float32 arrays:
///   U: m × rank (left singular vectors)
///   singularValues: rank (non-increasing, all ≥ 0)
///   Vt: rank × n (rows are right singular vectors)
///   rank: k (requested truncation; ≤ min(m, n))
public struct SVDResult: Sendable {
    /// Left singular vectors, row-major m × rank.
    public let U: [[Float]]
    /// Singular values in non-increasing order (all ≥ 0).
    public let singularValues: [Float]
    /// Right singular vectors (Vᵀ), row-major rank × n.
    /// Row i of Vt is the i-th right singular vector.
    public let Vt: [[Float]]
    /// Requested truncation rank k.
    public let rank: Int

    public init(U: [[Float]], singularValues: [Float], Vt: [[Float]], rank: Int) {
        self.U = U
        self.singularValues = singularValues
        self.Vt = Vt
        self.rank = rank
    }
}
