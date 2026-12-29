// MatrixNMFFactorization.swift
//
// The result of one GLK matrix-tier NMF pass. The algorithm and its
// substrate delegation are described in MatrixNMF.swift.

import Foundation

// MARK: - Result

/// Output of one NMF factorization pass over the GLK co-occurrence matrix.
///
/// Factor matrices hold Float32 values, which is the precision of the
/// substrate canonical `NMFAlternatingLeastSquares`. Reconstruction error
/// is the RMS metric: `sqrt(||O - W·H||² / (m·n))`.
public struct MatrixNMFFactorization: Sendable, Equatable, Codable {

    /// W matrix in row-major dense layout. Shape: `rows × k`. Float32.
    public let w: [Float32]

    /// H matrix in row-major dense layout. Shape: `k × cols`. Float32.
    public let h: [Float32]

    public let rows: Int
    public let cols: Int
    public let k: Int

    /// Final RMS reconstruction error `sqrt(||O - W·H||² / (rows·cols))`.
    /// This is the substrate canonical error metric (normalized RMS).
    public let reconstructionError: Float32

    public init(w: [Float32],
                h: [Float32],
                rows: Int,
                cols: Int,
                k: Int,
                reconstructionError: Float32) {
        self.w = w
        self.h = h
        self.rows = rows
        self.cols = cols
        self.k = k
        self.reconstructionError = reconstructionError
    }

    /// Loading for one row: the K-dimensional latent factor vector (Float32).
    public func loadings(forRow row: Int) -> [Float32] {
        precondition((0..<rows).contains(row), "row out of range")
        return (0..<k).map { j in w[row * k + j] }
    }
}
