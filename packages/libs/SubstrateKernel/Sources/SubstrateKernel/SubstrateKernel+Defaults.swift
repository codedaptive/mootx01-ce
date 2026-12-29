// SubstrateKernel+Defaults.swift: the protocol's default implementations.

import SubstrateTypes

// MARK: - Default implementations for batched ops
//
// Protocol extensions give every conformer correct batched
// behavior via loops over the pair-at-a-time ops. A backend with
// a faster batched path overrides the method directly.

extension SubstrateKernel {
    public var kind: KernelKind { .scalar }

    public func hammingDistanceBatch(probe: Fingerprint256,
                                     candidates: [Fingerprint256]) -> [Int] {
        return candidates.map { hammingDistance256(probe, $0) }
    }

    public func simhashBlockBatch(inputs: [[UInt64]],
                                  family: HyperplaneFamily) -> [UInt64] {
        // The protocol exposes simhashCompute(subhashes:families:),
        // which projects four subhashes against four families. The
        // single-block batched variant is a thin wrapper that
        // dispatches each input through the same one-family
        // projection: caller folds the four-block composition into
        // four calls of this method, one per family.
        return inputs.map { input in
            SimHash.block(over: input, family: family)
        }
    }

    public func floatSimHashProjectBatch(vectors: [[Float]],
                                         planes: FloatSimHashPlanes) -> [Fingerprint256] {
        return vectors.map { floatSimHashProject(vector: $0, planes: planes) }
    }

    public func orReduceBatch(batches: [[Fingerprint256]]) -> [Fingerprint256] {
        return batches.map { orReduce256($0) }
    }

    /// Reference count-fold. Delegates to `CountVector256.fold`, the
    /// single canonical accumulation. SimdKernel overrides this with a
    /// bit-sliced counter, gated bit for bit against this reference.
    public func countFold256(_ fingerprints: [Fingerprint256]) -> CountVector256 {
        return CountVector256.fold(fingerprints)
    }

    public func countFoldBatch(batches: [[Fingerprint256]]) -> [CountVector256] {
        return batches.map { countFold256($0) }
    }

    /// Scalar reference for `floatSimHashProject` — the canonical oracle (I-25).
    /// For each of the 256 hyperplanes, accumulate the signed sum
    /// `Σ_i plane(k,i) * vector[i]` in coordinate order (the fixed reduction
    /// order every backend must reproduce; FP `+` is non-associative, so the
    /// order is part of the contract), and set bit k when the sum is positive.
    /// Empty input projects to the zero fingerprint. No backend in this package
    /// overrides this single-vector method. SimdKernel overrides the batch form,
    /// `floatSimHashProjectBatch`, and each element it returns equals this method's result.
    /// Bit-identical to `SubstrateML.FloatSimHash.project` for the
    /// planes that `FloatSimHash.planes(seed:dim:)` materializes.
    public func floatSimHashProject(vector: [Float], planes: FloatSimHashPlanes) -> Fingerprint256 {
        guard !vector.isEmpty else { return .zero }
        let dim = vector.count
        // Invariant: planes must be materialised for exactly this vector
        // dimensionality.  A dim mismatch means the caller built the planes
        // for a different embedding size; the inner loop would index out of
        // bounds on signBits and produce nonsense bits with no other signal.
        // Fail loudly here rather than silently corrupt every downstream
        // conformance result (SUBSTRATEKERNEL_SPEC § 5.4).
        precondition(
            planes.dim == dim,
            "FloatSimHashPlanes.dim (\(planes.dim)) must equal vector.count (\(dim))"
        )
        // Sign bits are packed row-major: plane k, coordinate i is bit
        // k * dim + i, 64 bits to a word. 256 planes of dim bits need
        // ceil(256 * dim / 64) words; the check below rejects shorter input.
        let expectedWords = (256 * dim + 63) / 64
        precondition(
            planes.signBits.count >= expectedWords,
            "FloatSimHashPlanes.signBits too short: need \(expectedWords) words, got \(planes.signBits.count)"
        )
        // Indexed while loops over borrowed buffers avoid Range iteration overhead
        // in unoptimised (Debug) builds while preserving the reduction order.
        return planes.signBits.withUnsafeBufferPointer { signs in
            vector.withUnsafeBufferPointer { values in
                var blocks: [UInt64] = [0, 0, 0, 0]
                var k = 0
                while k < 256 {
                    var sum: Float = 0
                    let base = k * dim
                    var i = 0
                    while i < dim {
                        let bitIndex = base + i
                        let isPositive = (signs[bitIndex >> 6] >> UInt64(bitIndex & 63)) & 1 == 1
                        let plane: Float = isPositive ? 1 : -1
                        sum += plane * values[i]
                        i += 1
                    }
                    if sum > 0 {
                        blocks[k / 64] |= (UInt64(1) << UInt64(k % 64))
                    }
                    k += 1
                }
                return Fingerprint256(
                    block0: blocks[0], block1: blocks[1], block2: blocks[2], block3: blocks[3])
            }
        }
    }
}
