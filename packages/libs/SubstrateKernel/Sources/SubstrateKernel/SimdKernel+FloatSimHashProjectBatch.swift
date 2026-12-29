// SimdKernel+FloatSimHashProjectBatch.swift: SimdKernel's batch float SimHash and its crossover.

import simd
import SubstrateTypes

extension SimdKernel {
    // MARK: - floatSimHashProjectBatch via vertical SIMD over hyperplanes

    /// Vector count from which `floatSimHashProjectBatch` switches from the per-vector protocol
    /// default to the vertical SIMD path. Below it the default runs; at or above it the ±1 plane
    /// layout is built once and reused for every vector. SUBSTRATEKERNEL_SPEC §5.4 states the
    /// crossover as "batch ≥ 4"; this package carries no timing that measures it.
    static let floatSimHashBatchCrossover = 4

    /// Batch float SimHash. Each `SIMD4<Float>` lane is one hyperplane's signed-sum accumulation,
    /// and the four lanes of a group are four consecutive planes. The per-coordinate ±1 layout is
    /// built once and reused for non-empty vectors when the batch reaches the crossover.
    ///
    /// Bit identity with `floatSimHashProject`: each lane adds `±vector[i]` in coordinate order
    /// i = 0..<dim, the same sequence of IEEE operations as the scalar reference. The product is
    /// exact (a sign flip), so it is the same whether or not the multiply and add are fused. The
    /// strict `> 0` test matches the scalar test.
    ///
    /// Guards match the scalar reference. An empty vector gives `.zero` before any dimension check.
    /// A non-empty vector whose count is not `planes.dim` is a precondition failure. A `signBits`
    /// array shorter than `ceil(256 * dim / 64)` words is a precondition failure.
    public func floatSimHashProjectBatch(vectors: [[Float]],
                                         planes: FloatSimHashPlanes) -> [Fingerprint256] {
        guard vectors.count >= Self.floatSimHashBatchCrossover else {
            return vectors.map { floatSimHashProject(vector: $0, planes: planes) }
        }
        var out = [Fingerprint256](repeating: .zero, count: vectors.count)
        guard vectors.contains(where: { !$0.isEmpty }) else { return out }

        let dim = planes.dim
        for vector in vectors where !vector.isEmpty {
            precondition(
                planes.dim == vector.count,
                "FloatSimHashPlanes.dim (\(planes.dim)) must equal vector.count (\(vector.count))")
        }
        let expectedWords = (256 * dim + 63) / 64
        precondition(
            planes.signBits.count >= expectedWords,
            "FloatSimHashPlanes.signBits too short: need \(expectedWords) words, got \(planes.signBits.count)")

        // Layout, built once per batch. Entry g * dim + i holds, for planes 4g..4g+3, the sign
        // +1 or -1 at coordinate i. Plane k, coordinate i is bit k * dim + i, as in the scalar path.
        let groups = 256 / 4
        // Indexed while loops over borrowed buffers reduce Range iteration overhead
        // in unoptimised (Debug) builds without changing the SIMD reduction order.
        let signs = planes.signBits.withUnsafeBufferPointer { words in
            var signs = [SIMD4<Float>]()
            signs.reserveCapacity(groups * dim)
            var g = 0
            while g < groups {
                var i = 0
                while i < dim {
                    let b0 = 4 * g * dim + i
                    let b1 = b0 + dim
                    let b2 = b1 + dim
                    let b3 = b2 + dim
                    signs.append(SIMD4<Float>(
                        (words[b0 >> 6] >> UInt64(b0 & 63)) & 1 == 1 ? 1 : -1,
                        (words[b1 >> 6] >> UInt64(b1 & 63)) & 1 == 1 ? 1 : -1,
                        (words[b2 >> 6] >> UInt64(b2 & 63)) & 1 == 1 ? 1 : -1,
                        (words[b3 >> 6] >> UInt64(b3 & 63)) & 1 == 1 ? 1 : -1))
                    i += 1
                }
                g += 1
            }
            return signs
        }

        signs.withUnsafeBufferPointer { signs in
            for (slot, vector) in vectors.enumerated() where !vector.isEmpty {
                out[slot] = vector.withUnsafeBufferPointer { values in
                    var blocks: [UInt64] = [0, 0, 0, 0]
                    var g = 0
                    while g < groups {
                        var acc = SIMD4<Float>(repeating: 0)
                        let base = g * dim
                        var i = 0
                        while i < dim {
                            acc += signs[base + i] * SIMD4<Float>(repeating: values[i])
                            i += 1
                        }
                        for j in 0..<4 where acc[j] > 0 {
                            let k = 4 * g + j
                            blocks[k / 64] |= (UInt64(1) << UInt64(k % 64))
                        }
                        g += 1
                    }
                    return Fingerprint256(
                        block0: blocks[0], block1: blocks[1], block2: blocks[2], block3: blocks[3])
                }
            }
        }
        return out
    }
}
