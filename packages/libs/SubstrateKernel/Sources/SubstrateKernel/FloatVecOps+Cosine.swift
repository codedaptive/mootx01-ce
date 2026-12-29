// FloatVecOps+Cosine.swift: cosine similarity of unit vectors.

extension FloatVecOps {
    // MARK: - Cosine similarity (unit-vector inputs)

    /// Cosine similarity between two L2-normalised float vectors.
    ///
    /// For unit vectors, cosine similarity equals the dot product.
    /// Callers MUST normalise both inputs with `l2Normalize` before
    /// calling this function.
    ///
    /// In Debug builds, an `assert` fires when either non-empty input has
    /// a norm that deviates from 1.0 by more than 1e-5, catching callers
    /// that forgot to normalise. In Release builds the check is compiled
    /// away. Empty inputs are exempt.
    ///
    /// Precondition: `a.count == b.count`.
    ///
    /// - Returns: Cosine similarity in `[-1.0, 1.0]`.
    @inlinable
    public static func cosine(_ a: [Float], _ b: [Float]) -> Float {
        precondition(a.count == b.count,
                     "FloatVecOps.cosine: dimension mismatch \(a.count) ≠ \(b.count)")
        assert({
            let normA = a.reduce(Float(0)) { $0 + $1 * $1 }.squareRoot()
            let normB = b.reduce(Float(0)) { $0 + $1 * $1 }.squareRoot()
            return (a.isEmpty || abs(normA - 1.0) < 1e-5) &&
                   (b.isEmpty || abs(normB - 1.0) < 1e-5)
        }(), "FloatVecOps.cosine: inputs must be L2-normalised (call l2Normalize first)")
        // Unit vectors: cosine similarity equals the dot product.
        var sum: Float = 0.0
        for i in 0..<a.count { sum += a[i] * b[i] }
        return sum
    }
}
