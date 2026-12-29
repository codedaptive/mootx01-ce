// FloatSimHashBatchTests.swift
//
// The batch float SimHash projection, floatSimHashProjectBatch(vectors:planes:). The
// canonical table below was computed outside this repository by an independent Python
// implementation of the generator defined in this file (SplitMix64 for the planes and the
// vectors, float32 rounding per operation). The Rust port asserts the same table, so both
// ports agree bit for bit.

import Testing
import SubstrateTypes
@testable import SubstrateKernel

/// SplitMix64, defined here: state += 0x9E3779B97F4A7C15;
/// z = state; z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9; z = (z ^ (z >> 27)) * 0x94D049BB133111EB;
/// return z ^ (z >> 31). Every operation wraps on UInt64.
private struct SplitMix64Stream {
    private var state: UInt64

    init(seed: UInt64) {
        state = seed
    }

    mutating func next() -> UInt64 {
        state = state &+ 0x9E37_79B9_7F4A_7C15
        var z = state
        z = (z ^ (z >> 30)) &* 0xBF58_476D_1CE4_E5B9
        z = (z ^ (z >> 27)) &* 0x94D0_49BB_1331_11EB
        return z ^ (z >> 31)
    }
}

/// Planes for dimension `dim`: a fresh SplitMix64(0x5EED5EED). The sign words are the first
/// ceil(256 * dim / 64) outputs, which is 4 * dim words. Bit k * dim + i set means +1 for
/// coordinate i of hyperplane k.
private func canonicalPlanes(dim: Int) -> FloatSimHashPlanes {
    var g = SplitMix64Stream(seed: 0x5EED_5EED)
    let words = (256 * dim + 63) / 64
    var signBits: [UInt64] = []
    signBits.reserveCapacity(words)
    for _ in 0..<words {
        signBits.append(g.next())
    }
    return FloatSimHashPlanes(dim: dim, signBits: signBits)
}

/// The five canonical vectors for dimension `dim`: a fresh SplitMix64(0xF10A7), vector-major,
/// each component Float(x >> 40) / 8388608.0 - 1.0. Each step is exact in float32.
private func canonicalVectors(dim: Int) -> [[Float]] {
    var g = SplitMix64Stream(seed: 0xF10A7)
    var vectors: [[Float]] = []
    for _ in 0..<5 {
        var v: [Float] = []
        v.reserveCapacity(dim)
        for _ in 0..<dim {
            v.append(Float(g.next() >> 40) / 8_388_608.0 - 1.0)
        }
        vectors.append(v)
    }
    return vectors
}

/// One row of the canonical table: the fingerprint of vector `vector` at dimension `dim`.
private struct CanonicalRow {
    let dim: Int
    let vector: Int
    let expected: Fingerprint256
}

private enum CanonicalTable {
    /// Expected fingerprints (block0 block1 block2 block3) per dimension and vector index. The
    /// table was generated outside this repository by an independent Python implementation of
    /// the generator defined above, with float32 rounding per operation.
    static let rows: [CanonicalRow] = [
        CanonicalRow(dim: 1, vector: 0, expected: Fingerprint256(block0: 0x99a4_143d_3458_5f45, block1: 0xfc18_d87f_cc9c_a7a3, block2: 0x7220_ff96_60d1_3a72, block3: 0x64ff_c884_7b7f_23c0)),
        CanonicalRow(dim: 1, vector: 1, expected: Fingerprint256(block0: 0x99a4_143d_3458_5f45, block1: 0xfc18_d87f_cc9c_a7a3, block2: 0x7220_ff96_60d1_3a72, block3: 0x64ff_c884_7b7f_23c0)),
        CanonicalRow(dim: 1, vector: 2, expected: Fingerprint256(block0: 0x99a4_143d_3458_5f45, block1: 0xfc18_d87f_cc9c_a7a3, block2: 0x7220_ff96_60d1_3a72, block3: 0x64ff_c884_7b7f_23c0)),
        CanonicalRow(dim: 1, vector: 3, expected: Fingerprint256(block0: 0x665b_ebc2_cba7_a0ba, block1: 0x03e7_2780_3363_585c, block2: 0x8ddf_0069_9f2e_c58d, block3: 0x9b00_377b_8480_dc3f)),
        CanonicalRow(dim: 1, vector: 4, expected: Fingerprint256(block0: 0x665b_ebc2_cba7_a0ba, block1: 0x03e7_2780_3363_585c, block2: 0x8ddf_0069_9f2e_c58d, block3: 0x9b00_377b_8480_dc3f)),
        CanonicalRow(dim: 7, vector: 0, expected: Fingerprint256(block0: 0xb83a_66f9_6e9c_5afd, block1: 0x4cdb_f700_4b3f_cea8, block2: 0x0012_b470_78fc_dc86, block3: 0xd1fd_40f9_b2fa_0a54)),
        CanonicalRow(dim: 7, vector: 1, expected: Fingerprint256(block0: 0xc305_a9ee_d918_6d7a, block1: 0x3e26_8bc9_48d4_7363, block2: 0x9fbb_cd02_0309_59b8, block3: 0x9285_6317_5746_308b)),
        CanonicalRow(dim: 7, vector: 2, expected: Fingerprint256(block0: 0x346d_ba82_46ef_b194, block1: 0xe1dc_c437_f54b_3df5, block2: 0xe36b_376b_b6a4_a3ad, block3: 0xc86e_ba22_e91d_5463)),
        CanonicalRow(dim: 7, vector: 3, expected: Fingerprint256(block0: 0xf9d1_5d79_3c61_846a, block1: 0x3195_bc77_ca0f_519f, block2: 0x1500_b805_dc69_8600, block3: 0x7f1b_9d99_d92d_4a9b)),
        CanonicalRow(dim: 7, vector: 4, expected: Fingerprint256(block0: 0x9ce1_d370_0ce7_b00e, block1: 0x8341_30b4_da8f_b099, block2: 0x42e5_7ab4_1970_b275, block3: 0x3d62_b626_e82c_cdfb)),
        CanonicalRow(dim: 64, vector: 0, expected: Fingerprint256(block0: 0xc8c7_54ee_3ce3_3095, block1: 0xab8e_4ed9_508b_d759, block2: 0xe9ba_2080_553f_ac01, block3: 0xd378_d1e3_49da_beb7)),
        CanonicalRow(dim: 64, vector: 1, expected: Fingerprint256(block0: 0x5f72_76c5_16a0_d7da, block1: 0xc65c_fdd3_076d_9bdf, block2: 0x7634_5548_bb21_d6d6, block3: 0xcf76_2e50_f7a5_7b51)),
        CanonicalRow(dim: 64, vector: 2, expected: Fingerprint256(block0: 0xa6a2_cb3b_30d3_0236, block1: 0x1847_0fb5_7c50_6fe1, block2: 0xedba_d576_6a1b_5821, block3: 0xa6f5_a67d_0ed3_d42a)),
        CanonicalRow(dim: 64, vector: 3, expected: Fingerprint256(block0: 0xe746_2ac5_dac9_c812, block1: 0x517f_b504_a63a_2c97, block2: 0x3625_8da5_2972_379d, block3: 0x2e3b_2e91_71c4_616f)),
        CanonicalRow(dim: 64, vector: 4, expected: Fingerprint256(block0: 0x6f59_16d6_c17e_ece3, block1: 0x8df9_83e0_b055_b89f, block2: 0x6371_c2be_1db8_637c, block3: 0x753c_2f30_f9af_2ac2)),
        CanonicalRow(dim: 384, vector: 0, expected: Fingerprint256(block0: 0x6279_eb34_9caf_f629, block1: 0x3296_8743_199b_bf27, block2: 0x0a90_6f9e_c1c5_92bd, block3: 0x0ae1_51c8_6e89_143b)),
        CanonicalRow(dim: 384, vector: 1, expected: Fingerprint256(block0: 0xae5d_46c1_1cb9_dcc7, block1: 0xb524_cee3_e12c_05d4, block2: 0xd17f_5671_a49d_6872, block3: 0xa0cf_da0b_3aec_fba2)),
        CanonicalRow(dim: 384, vector: 2, expected: Fingerprint256(block0: 0x2ff6_e7fc_32e0_5068, block1: 0x7cc5_359f_11b7_4864, block2: 0x824f_8fcf_34f0_d667, block3: 0x948d_8e44_c7ff_510d)),
        CanonicalRow(dim: 384, vector: 3, expected: Fingerprint256(block0: 0xefd5_62b3_a731_0ef6, block1: 0x353b_59c0_6187_a9df, block2: 0xfb08_5407_6466_7e71, block3: 0xfff5_961f_b338_7323)),
        CanonicalRow(dim: 384, vector: 4, expected: Fingerprint256(block0: 0x4555_fe57_f2a9_f188, block1: 0xf3f4_7ad7_8a58_4274, block2: 0x4805_a885_e6fc_cc68, block3: 0xba9d_a67b_474b_cc2e)),
    ]

    static let dims: [Int] = [1, 7, 64, 384]
}

/// Batch input for the SIMD-versus-scalar comparison: `count` vectors of length `dim`.
/// Slot 0 is all +0.0, so every plane sum is exactly 0.0 and the fingerprint must be .zero.
/// Slot 1 is all -0.0, which also gives zero sums. Slot 2 alternates -0.0 with random values.
/// Every other slot is random, drawn from SplitMix64(seed) with the canonical component formula.
private func adversarialVectors(dim: Int, count: Int, seed: UInt64) -> [[Float]] {
    var g = SplitMix64Stream(seed: seed)
    var out: [[Float]] = []
    for j in 0..<count {
        var v: [Float] = []
        v.reserveCapacity(dim)
        for _ in 0..<dim {
            v.append(Float(g.next() >> 40) / 8_388_608.0 - 1.0)
        }
        switch j {
        case 0:
            v = [Float](repeating: 0.0, count: dim)
        case 1:
            v = [Float](repeating: -0.0, count: dim)
        case 2:
            for i in stride(from: 0, to: dim, by: 2) {
                v[i] = -0.0
            }
        default:
            break
        }
        out.append(v)
    }
    return out
}

@Suite("floatSimHashProjectBatch")
struct FloatSimHashBatchTests {

    @Test("generator self-check: dim 7 plane words and vector 0 prefix match the documented values")
    func generatorSelfCheck() {
        let planes = canonicalPlanes(dim: 7)
        #expect(planes.signBits[0] == 0x99a4_143d_3458_5f45)
        #expect(planes.signBits[1] == 0xfc18_d87f_cc9c_a7a3)
        let vectors = canonicalVectors(dim: 7)
        #expect(vectors[0][0] == 0.12227368354797363)
        #expect(vectors[0][1] == 0.6055828332901001)
    }

    @Test("ScalarKernel single projection equals every canonical table row")
    func scalarSingleProjectionMatchesTable() {
        let kernel = ScalarKernel()
        for dim in CanonicalTable.dims {
            let planes = canonicalPlanes(dim: dim)
            let vectors = canonicalVectors(dim: dim)
            for row in CanonicalTable.rows where row.dim == dim {
                let actual = kernel.floatSimHashProject(vector: vectors[row.vector], planes: planes)
                #expect(actual == row.expected, "dim \(dim) vector \(row.vector)")
            }
        }
    }

    @Test("batch projection on every kernel kind equals every canonical table row")
    func batchOnEveryKindMatchesTable() {
        // Metal is included only when a device exists; otherwise kernel(of: .metal) falls back to scalar.
        var kinds: [KernelKind] = [.scalar, .simd, .neon]
        #if canImport(Metal)
        if MetalKernel() != nil {
            kinds.append(.metal)
        }
        #endif
        for kind in kinds {
            let kernel = PortableKernel.kernel(of: kind)
            for dim in CanonicalTable.dims {
                let planes = canonicalPlanes(dim: dim)
                let vectors = canonicalVectors(dim: dim)
                let out = kernel.floatSimHashProjectBatch(vectors: vectors, planes: planes)
                #expect(out.count == vectors.count, "kind \(kind) dim \(dim): batch count")
                guard out.count == vectors.count else { continue }
                for row in CanonicalTable.rows where row.dim == dim {
                    #expect(out[row.vector] == row.expected, "kind \(kind) dim \(dim) vector \(row.vector)")
                }
            }
        }
    }

    @Test("SimdKernel batch equals ScalarKernel per vector, bit for bit, across the batch crossover and dims 1-384")
    func simdBatchEqualsScalarPerVector() {
        // Neither path chunks over vectors or coordinates: the SIMD4 lanes are four of the 256
        // hyperplanes and each vector is projected on its own. What can differ is the dispatch
        // (below the crossover of 4 the per-vector default runs, at or above it the vertical
        // path) and where plane rows fall in the 64-bit sign words. The small dims carry the selected
        // batch sizes. Dim 97 (rows spanning several words, unaligned) and dim 384 (the production
        // dim) run at the crossover, on the vertical path, with slots 0-2 and one random vector.
        let cases: [(dims: [Int], sizes: [Int])] = [
            ([1, 3, 7], [0, 1, 2, 3, 4, 5, 8, 17]),
            ([97, 384], [4]),
        ]
        let scalar = ScalarKernel()
        let simd = SimdKernel()
        for (dims, sizes) in cases {
            for dim in dims {
                let planes = canonicalPlanes(dim: dim)
                for n in sizes {
                    let seed: UInt64 = 0xB47C_4000 &+ UInt64(dim) &* 1_000 &+ UInt64(n)
                    let vectors = adversarialVectors(dim: dim, count: n, seed: seed)
                    let expected = vectors.map { scalar.floatSimHashProject(vector: $0, planes: planes) }
                    let actual = simd.floatSimHashProjectBatch(vectors: vectors, planes: planes)
                    #expect(actual == expected, "dim \(dim) batch size \(n)")
                    if n > 0 {
                        // Slot 0 is the all-+0.0 vector: every plane sum is 0.0, so the result is .zero.
                        #expect(actual[0] == Fingerprint256.zero, "dim \(dim) batch size \(n): all-zero vector")
                    }
                }
            }
        }
    }

    @Test("batch with an empty vector element yields .zero in that slot, below and above the crossover")
    func emptyVectorElementGivesZeroSlot() {
        let dim = 7
        let planes = canonicalPlanes(dim: dim)
        let v = canonicalVectors(dim: dim)
        let kernels: [any SubstrateKernel] = [ScalarKernel(), SimdKernel()]
        // The SIMD path switches at a crossover of 4 vectors (contract constant), so both sides are covered.
        let batches: [[[Float]]] = [
            [v[0], [], v[2]],
            [v[0], [], v[2], [], v[4]],
        ]
        let scalar = ScalarKernel()
        for kernel in kernels {
            for batch in batches {
                let out = kernel.floatSimHashProjectBatch(vectors: batch, planes: planes)
                #expect(out.count == batch.count, "kind \(kernel.kind) batch size \(batch.count): batch count")
                guard out.count == batch.count else { continue }
                for (slot, vector) in batch.enumerated() {
                    if vector.isEmpty {
                        #expect(out[slot] == Fingerprint256.zero,
                                "kind \(kernel.kind) batch size \(batch.count) slot \(slot): empty vector must give .zero")
                    } else {
                        #expect(out[slot] == scalar.floatSimHashProject(vector: vector, planes: planes),
                                "kind \(kernel.kind) batch size \(batch.count) slot \(slot)")
                    }
                }
            }
        }
    }
}
