// FloatSimHashBatchTests.swift
//
// Contract tests for `FloatSimHash.projectBatch(vectors:seed:)`, the batched
// form of `FloatSimHash.project(vector:seed:)` (Sources/SubstrateML/FloatSimHash.swift).
//
// The batch entry point has one invariant, bit-identity with the per-vector
// oracle:
//   - `result.count == vectors.count`
//   - `result[i] == FloatSimHash.project(vector: vectors[i], seed: seed)` for
//     every index, for any mix of dimensions, including empty vectors (which
//     project to the zero fingerprint).
// The oracle is the per-vector `project`. No golden fingerprints are stored
// here; every expectation is computed from that oracle.
//
// project and projectBatch share one platform-kernel selection per process,
// their only Intellectus emission. One non-empty test per seed calls
// checkUniformBatches or checkMixedDimension, which select under GlobalTestLock
// in shared mode, then run unlocked without holding up exclusive sink tests.
// Uniform counts run concurrently within each dimension. Empty-input tests
// keep shared bodies.

import Testing
import SubstrateTypes
@testable import SubstrateML

/// Forces FloatSimHash's one-time kernel selection, its only Intellectus
/// emission, under the shared lock so the rest of the test can run unlocked.
private func selectFloatSimHashKernel() async {
    await GlobalTestLock.shared.withSharedLock {
        _ = FloatSimHash.project(vector: [1], seed: 0)
    }
}

@Suite struct FloatSimHashBatchTests {

    /// Seeds covering the zero seed, the smallest nonzero seed, an ASCII-tagged
    /// seed (0x4644_435F_5631_5F50 is the bytes "FDC_V1_P"), and the conventional
    /// 0xDEAD_BEEF_CAFE_F00D. Each seed selects a different plane set, so a batch
    /// path that reused one seed's planes for another would fail here.
    private let seeds: [UInt64] = [0, 1, 0x4644_435F_5631_5F50, 0xDEAD_BEEF_CAFE_F00D]

    /// Deterministic test vector of length `dim`. Components follow a cycle of
    /// 13 levels -6...6. Sign-mixed inputs can produce sums near zero, where a
    /// reordered reduction could flip a sign bit and expose a batch mismatch.
    /// `salt` shifts the cycle so vectors in one batch differ from each other.
    private static func v(_ dim: Int, _ salt: Int) -> [Float] {
        (0..<dim).map { i -> Float in Float((i * 31 + salt * 7) % 13) - 6.0 }
    }

    /// Compares `got` with precomputed per-vector oracle fingerprints for every
    /// index both arrays cover. Length mismatches are reported by the caller,
    /// so this helper compares only the overlapping prefix.
    /// `label` names the mixed-batch case in the failure.
    private static func expectElementwiseEqual(
        _ got: [Fingerprint256],
        _ expectedByIndex: [Fingerprint256],
        label: String
    ) {
        for i in 0..<min(got.count, expectedByIndex.count) {
            let expected = expectedByIndex[i]
            #expect(got[i] == expected, "projectBatch[\(i)] differs from project(vector:seed:) at \(label)")
        }
    }

    /// Uniform batches with seed zero.
    @Test func uniformBatchesMatchPerVectorProjectSeedZero() async {
        // slow: intrinsic work (S-343): this seed’s dims [1, 7, 384] x counts grid runs through projectBatch and plane generation,
        // compared per vector with FloatSimHash.project; SIMD starts at 4 vectors on arm64. The grid is the asserted twin set (R-14).
        await Self.checkUniformBatches(seed: seeds[0])
    }

    /// Uniform batches with seed one.
    @Test func uniformBatchesMatchPerVectorProjectSeedOne() async {
        // slow: intrinsic work (S-343): this seed’s dims [1, 7, 384] x counts grid runs through projectBatch and plane generation,
        // compared per vector with FloatSimHash.project; SIMD starts at 4 vectors on arm64. The grid is the asserted twin set (R-14).
        await Self.checkUniformBatches(seed: seeds[1])
    }

    /// Uniform batches with the ASCII-tagged seed 0x4644_435F_5631_5F50.
    @Test func uniformBatchesMatchPerVectorProjectSeedAsciiTag() async {
        // slow: intrinsic work (S-343): this seed’s dims [1, 7, 384] x counts grid runs through projectBatch and plane generation,
        // compared per vector with FloatSimHash.project; SIMD starts at 4 vectors on arm64. The grid is the asserted twin set (R-14).
        await Self.checkUniformBatches(seed: seeds[2])
    }

    /// Uniform batches with seed 0xDEAD_BEEF_CAFE_F00D.
    @Test func uniformBatchesMatchPerVectorProjectSeedDeadBeef() async {
        // slow: intrinsic work (S-343): this seed’s dims [1, 7, 384] x counts grid runs through projectBatch and plane generation,
        // compared per vector with FloatSimHash.project; SIMD starts at 4 vectors on arm64. The grid is the asserted twin set (R-14).
        await Self.checkUniformBatches(seed: seeds[3])
    }

    /// Checks uniform batches for one seed; Swift Testing runs one test per seed.
    /// Dimensions: 1 (one coordinate per plane), 7 (some planes' sign bits cross
    /// 64-bit word boundaries), 384 (MiniLM embedding size; six words per plane).
    /// Counts 0 through 5 cover the `projectBatch` grouping boundary at 2 and,
    /// on arm64, the SimdKernel vertical SIMD boundary at 4. Count 7 is odd and
    /// above both boundaries; neither port has a wider batch path, so a larger
    /// count covers no other branch. After locked kernel selection, dimensions
    /// run sequentially. Within each dimension, checkUniformBatches computes the
    /// oracle serially to encourage cached-plane reuse, then checks counts in
    /// concurrent child tasks. Vector i does not depend on the count, so each
    /// count uses the same oracle prefix.
    private static func checkUniformBatches(seed: UInt64) async {
        await selectFloatSimHashKernel()
        let dims = [1, 7, 384]
        let counts = [0, 1, 2, 3, 4, 5, 7]
        let maxCount = counts.max()!
        for dim in dims {
            let expected = (0..<maxCount).map {
                FloatSimHash.project(vector: Self.v(dim, $0), seed: seed)
            }
            await withTaskGroup(of: Void.self) { group in
                for count in counts {
                    group.addTask {
                        let batch = (0..<count).map { Self.v(dim, $0) }
                        let got = FloatSimHash.projectBatch(vectors: batch, seed: seed)
                        let label = "seed=\(seed) dim=\(dim) count=\(count)"
                        let gotCount = got.count
                        #expect(gotCount == count, "projectBatch count mismatch at \(label): got \(gotCount)")
                        for i in 0..<min(got.count, batch.count) {
                            #expect(got[i] == expected[i], "projectBatch[\(i)] differs from project(vector:seed:) at \(label)")
                        }
                    }
                }
            }
        }
    }

    /// Mixed-dimension batch with seed zero.
    @Test func mixedDimensionBatchMatchesPerVectorProjectSeedZero() async {
        // slow: intrinsic work (S-343): this seed’s batch of five 384-dim, two 7-dim, one 1-dim and one empty vector runs through
        // projectBatch and plane generation, compared per vector with FloatSimHash.project; this is the asserted twin input (R-14).
        await Self.checkMixedDimension(seed: seeds[0])
    }

    /// Mixed-dimension batch with seed one.
    @Test func mixedDimensionBatchMatchesPerVectorProjectSeedOne() async {
        // slow: intrinsic work (S-343): this seed’s batch of five 384-dim, two 7-dim, one 1-dim and one empty vector runs through
        // projectBatch and plane generation, compared per vector with FloatSimHash.project; this is the asserted twin input (R-14).
        await Self.checkMixedDimension(seed: seeds[1])
    }

    /// Mixed-dimension batch with the ASCII-tagged seed 0x4644_435F_5631_5F50.
    @Test func mixedDimensionBatchMatchesPerVectorProjectSeedAsciiTag() async {
        // slow: intrinsic work (S-343): this seed’s batch of five 384-dim, two 7-dim, one 1-dim and one empty vector runs through
        // projectBatch and plane generation, compared per vector with FloatSimHash.project; this is the asserted twin input (R-14).
        await Self.checkMixedDimension(seed: seeds[2])
    }

    /// Mixed-dimension batch with seed 0xDEAD_BEEF_CAFE_F00D.
    @Test func mixedDimensionBatchMatchesPerVectorProjectSeedDeadBeef() async {
        // slow: intrinsic work (S-343): this seed’s batch of five 384-dim, two 7-dim, one 1-dim and one empty vector runs through
        // projectBatch and plane generation, compared per vector with FloatSimHash.project; this is the asserted twin input (R-14).
        await Self.checkMixedDimension(seed: seeds[3])
    }

    /// Checks a mixed-dimension batch for one seed; Swift Testing runs one test
    /// per seed. Every entry must equal its own per-vector projection. The empty
    /// entry projects to zero, and applying one dimension's planes to every
    /// entry would fail on the dim 1 and dim 7 entries. After locked kernel
    /// selection, checkMixedDimension computes the batch and oracle in separate
    /// async-let child tasks, then compares them through expectElementwiseEqual.
    private static func checkMixedDimension(seed: UInt64) async {
        await selectFloatSimHashKernel()
        let batch: [[Float]] = [
            Self.v(384, 0), [], Self.v(7, 1), Self.v(384, 2), Self.v(1, 3),
            Self.v(384, 4), Self.v(7, 5), Self.v(384, 6), Self.v(384, 7),
        ]
        async let projected = FloatSimHash.projectBatch(vectors: batch, seed: seed)
        async let oracle = batch.map { FloatSimHash.project(vector: $0, seed: seed) }
        let (got, expectedByIndex) = await (projected, oracle)
        let label = "seed=\(seed) mixed-batch count=\(batch.count)"
        let gotCount = got.count
        #expect(gotCount == batch.count, "projectBatch count mismatch at \(label): got \(gotCount)")
        Self.expectElementwiseEqual(got, expectedByIndex, label: label)
    }

    /// Three empty vectors. Each entry projects to the zero fingerprint, and
    /// the result does not depend on the seed.
    @Test func allEmptyBatchIsZeroFingerprints() async {
        // Empty vectors return before kernel selection and cannot emit; this
        // short test keeps its whole body under the shared lock.
        await GlobalTestLock.shared.withSharedLock {
            let zero = Fingerprint256(block0: 0, block1: 0, block2: 0, block3: 0)
            let expected: [Fingerprint256] = [zero, zero, zero]
            for seed in seeds {
                let got = FloatSimHash.projectBatch(vectors: [[], [], []], seed: seed)
                #expect(got == expected, "all-empty batch at seed=\(seed) must be three zero fingerprints, got \(got)")
            }
        }
    }

    /// No vectors in, no fingerprints out, for every seed.
    @Test func emptyInputReturnsEmptyArray() async {
        // Empty input returns before kernel selection and cannot emit; this
        // short test keeps its whole body under the shared lock.
        await GlobalTestLock.shared.withSharedLock {
            for seed in seeds {
                let got = FloatSimHash.projectBatch(vectors: [], seed: seed)
                let gotCount = got.count
                #expect(got.isEmpty, "empty input at seed=\(seed) must return an empty array, got count \(gotCount)")
            }
        }
    }
}
