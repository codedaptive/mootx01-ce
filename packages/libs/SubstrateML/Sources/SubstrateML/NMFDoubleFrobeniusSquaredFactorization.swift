// NMFDoubleFrobeniusSquaredFactorization.swift
//
// Part of the experimental f64/Frobenius² NMF; the overview is in NMFDoubleFrobeniusSquared.swift.

import Foundation

// MARK: - Result

/// Output of one `NMFDoubleFrobeniusSquared` factorization pass.
///
/// All factor matrices are `Double` precision, matching the
/// double-precision algorithm. The reconstruction error is the
/// raw Frobenius² value `||O - W·H||_F^2`, NOT the normalized RMS.
///
/// NOTE: This is the experimental f64/Frobenius² variant (SUBSTRATEML_SPEC § 5.4b),
/// not validated for production. For production use, see
/// `NMFFactorization` (the result type of `NMFAlternatingLeastSquares`)
/// which uses `Float32` and RMS error.
public struct NMFDoubleFrobeniusSquaredFactorization: Sendable, Equatable, Codable {

    /// W matrix in row-major dense layout. Shape: `rows × rank`.
    /// `Double` precision — this is the f64 variant.
    public let w: [Double]

    /// H matrix in row-major dense layout. Shape: `rank × cols`.
    /// `Double` precision — this is the f64 variant.
    public let h: [Double]

    public let rows: Int
    public let cols: Int
    public let rank: Int

    /// Reconstruction error `||O - W·H||_F^2` (raw Frobenius squared).
    /// This is NOT the normalized RMS used by `NMFAlternatingLeastSquares`.
    public let reconstructionError: Double

    /// Number of multiplicative-update iterations executed.
    public let iterations: Int

    public init(w: [Double],
                h: [Double],
                rows: Int,
                cols: Int,
                rank: Int,
                reconstructionError: Double,
                iterations: Int) {
        self.w = w
        self.h = h
        self.rows = rows
        self.cols = cols
        self.rank = rank
        self.reconstructionError = reconstructionError
        self.iterations = iterations
    }

    /// Loading for one row: the rank-dimensional latent factor vector.
    /// Returns the row of W corresponding to `row`.
    public func loadings(forRow row: Int) -> [Double] {
        precondition((0..<rows).contains(row), "row out of range")
        return (0..<rank).map { j in w[row * rank + j] }
    }
}
