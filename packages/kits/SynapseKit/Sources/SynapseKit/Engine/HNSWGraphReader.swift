import Foundation

// MARK: - HNSWGraphReader

/// Read-only view of an `HNSWIndex`'s node, vector and norm arrays, valid for
/// the duration of one `HNSWIndex.withReader` call.
///
/// Every graph read — distance, truncation cut, layer search, bulk-build plan,
/// back-edge shrink — is a method here, so the sequential insert path and the
/// parallel bulk-build workers run one implementation. `@unchecked Sendable`:
/// the buffers are borrowed from the actor's arrays, which are not mutated
/// while any reader is alive (`withReader` returns before every mutation), so
/// concurrent workers only ever read them.
struct HNSWGraphReader: @unchecked Sendable {
    let nodes: UnsafeBufferPointer<HNSWIndex.Node>
    let vectors: UnsafeBufferPointer<Float>
    let norms: UnsafeBufferPointer<Float>
    let dim: Int

    /// The flat float slice holding node `idx`'s vector.
    func vector(_ idx: Int) -> UnsafeBufferPointer<Float> {
        UnsafeBufferPointer(rebasing: vectors[(idx * dim)..<((idx + 1) * dim)])
    }

    /// Cosine distance between a probe and node `nodeIdx`, given the probe's
    /// norm (`hnswVectorNorm(probe)`, computed once by the caller per probe).
    ///
    /// cosine distance = 1 − dot / (‖probe‖ × ‖node‖). Range [0, 2]; 0 =
    /// identical direction. Returns 1.0 for zero-norm vectors and for nodes
    /// with no usable vector (safe maximum-distance fallback).
    ///
    /// BIT-IDENTITY: both norms are stored results of `hnswVectorNorm`, whose
    /// sum of squares runs in index order — the order a per-call recomputation
    /// would use — and the dot product is a plain index-order Float sum. Swift
    /// does not reassociate or contract Float arithmetic, so this returns
    /// exactly the bits of the one-pass dot/norm/norm formula. The test
    /// `storedNormDistanceIsBitIdenticalToRecomputed` pins it.
    func distance(_ probe: UnsafeBufferPointer<Float>, _ probeNorm: Float, _ nodeIdx: Int) -> Float {
        let nodeNorm = norms[nodeIdx]
        guard dim > 0, probe.count == dim, nodeNorm != hnswNoVectorNorm else { return 1.0 }
        let base = nodeIdx * dim
        var dot: Float = 0
        for i in 0..<dim { dot += probe[i] * vectors[base + i] }
        let denom = probeNorm * nodeNorm
        guard denom > 0 else { return 1.0 }
        let sim = (dot / denom).clamped(to: -1.0...1.0)
        return 1.0 - sim
    }
}

// MARK: - Float.clamped helper

private extension Float {
    /// Clamp to a closed range without importing additional modules.
    func clamped(to range: ClosedRange<Float>) -> Float {
        Swift.max(range.lowerBound, Swift.min(range.upperBound, self))
    }
}
