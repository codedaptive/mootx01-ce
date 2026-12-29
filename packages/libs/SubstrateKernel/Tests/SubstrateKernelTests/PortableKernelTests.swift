// PortableKernelTests.swift
//
// Tests for the portable kernel layer:
// SubstrateKernel.swift (the protocol), ScalarKernel.swift (the reference),
// KernelKind.swift, PortableKernel.swift and PortableKernel+*.swift (the
// selector) plus the backend specializations reachable on the build host —
// PortableKernel-SIMD.swift (SimdKernel), PortableKernel-NEON.swift
// (NeonKernel), PortableKernel-Metal.swift (MetalKernel).
//
// Covers dispatcher selection (kernel(of:) / kernelForCurrentPlatform()), dispatcher output
// matching the scalar reference, count-fold conformance across kernel kinds and SIMD
// count-fold across plane-boundary sizes, and top-K tie-break, full-sort-prefix
// equivalence, degenerate k, and k much larger than the candidate count.
//
// It also asserts the cookbook §18.2 conformance contract: every host-reachable
// backend produces output bit-identical to ScalarKernel (the in-process oracle) for
// hammingDistance256, hammingDistanceBatch, hammingTopK, orReduce256, countFold256,
// and simhashBlockBatch.
//
// Backend reachability for the conformance sweep:
// SIMD and NEON are always reachable. Their sources import simd unconditionally,
// so this module builds only where simd exists. Metal is behind `canImport(Metal)`
// AND a non-nil default device.
// Kernels the host can't run are simply not exercised; the scalar
// reference is always present.

import Testing
@testable import SubstrateKernel
import SubstrateTypes

// MARK: - Deterministic fixtures (constants must match the Rust generators)

/// SplitMix-style cohort: 32 fingerprints from the SplitMix64 multiplier constants.
/// The constants must match the Rust generator for cross-port conformance.
private func orReduceFixture() -> [Fingerprint256] {
    (0..<32).map { n in
        let i = UInt64(n)
        return Fingerprint256(block0: i,
                              block1: i &* 0x9E3779B97F4A7C15,
                              block2: i &* 0xBF58476D1CE4E5B9,
                              block3: i &* 0x94D049BB133111EB)
    }
}

/// Cohort of `count` fingerprints; each block uses a distinct SplitMix64 multiplier.
private func countFoldFixture(_ count: Int) -> [Fingerprint256] {
    (0..<count).map { n in
        let i = UInt64(n)
        return Fingerprint256(block0: i &* 0x9E3779B97F4A7C15,
                              block1: i &* 0xBF58476D1CE4E5B9,
                              block2: i &* 0x94D049BB133111EB,
                              block3: i &* 0x2545F4914F6CDD1D)
    }
}

/// Deterministic xorshift64 fingerprints. `initialState` is the raw seed state;
/// callers apply any seed mixing before calling.
private func xorshiftFingerprints(initialState: UInt64, count: Int) -> [Fingerprint256] {
    var state = initialState
    func next() -> UInt64 {
        state ^= state << 13
        state ^= state >> 7
        state ^= state << 17
        return state
    }
    return (0..<count).map { _ in
        Fingerprint256(block0: next(), block1: next(), block2: next(), block3: next())
    }
}

/// Every kernel backend instantiable on the current build host. The
/// scalar reference is always first. SIMD and NEON are always appended,
/// as `kernel(of:)` returns them unconditionally. Metal is appended only
/// where `canImport(Metal)` holds and a system GPU exists.
private func reachableKernels() -> [SubstrateKernel] {
    var kernels: [SubstrateKernel] = [ScalarKernel(), SimdKernel(), NeonKernel()]
    #if canImport(Metal)
    if let metal = MetalKernel() { kernels.append(metal) }
    #endif
    return kernels
}

// MARK: - Dispatcher selection + scalar-equivalence

@Suite("PortableKernel dispatcher")
struct PortableKernelDispatcherTests {

    @Test("of_kind(.scalar) returns a scalar kernel")
    func ofKindScalarReturnsScalar() {
        #expect(PortableKernel.kernel(of: .scalar).kind == .scalar)
    }

    @Test("of_kind(.simd) returns a SIMD kernel")
    func ofKindSimdReturnsSimd() {
        // SimdKernel (PortableKernel-SIMD.swift) imports simd unconditionally,
        // so the module does not build without simd. kernel(of:) has no fallback.
        #expect(PortableKernel.kernel(of: .simd).kind == .simd)
    }

    // The three tests below call kernelForCurrentPlatform() — the package's
    // one telemetry emit site — so they hold GlobalTestLock: a concurrent
    // KernelTelemetryTests enabled-window would otherwise receive their
    // backend_selected emissions and fail its exact-count assertions.
    @Test("for_current_platform picks SIMD on arm64, scalar elsewhere")
    func forCurrentPlatformPicksSimdOnArm64() async {
        await GlobalTestLock.shared.withLock {
            #if arch(arm64)
            #expect(PortableKernel.kernelForCurrentPlatform().kind == .simd)
            #else
            #expect(PortableKernel.kernelForCurrentPlatform().kind == .scalar)
            #endif
        }
    }

    @Test("dispatcher OR-reduce matches the scalar reference")
    func dispatcherOrReduceMatchesScalar() async {
        await GlobalTestLock.shared.withLock {
            let fps = orReduceFixture()
            let s = ScalarKernel().orReduce256(fps)
            let d = PortableKernel.kernelForCurrentPlatform().orReduce256(fps)
            #expect(s == d)
        }
    }

    @Test("dispatcher Hamming distance matches the scalar reference")
    func dispatcherHammingDistanceMatchesScalar() async {
        await GlobalTestLock.shared.withLock {
            let a = Fingerprint256(block0: 0xCAFE_BABE, block1: 0xDEAD_BEEF,
                                   block2: 0x0123_4567_89AB_CDEF, block3: 0xFEDC_BA98_7654_3210)
            let b = Fingerprint256(block0: 0x1234_5678, block1: 0x9ABC_DEF0,
                                   block2: 0x0F0F_0F0F_0F0F_0F0F, block3: 0xF0F0_F0F0_F0F0_F0F0)
            let s = ScalarKernel().hammingDistance256(a, b)
            let d = PortableKernel.kernelForCurrentPlatform().hammingDistance256(a, b)
            #expect(s == d)
        }
    }
}

// MARK: - Count-fold conformance

@Suite("PortableKernel count-fold conformance")
struct PortableKernelCountFoldTests {

    /// Every KernelKind selectable through `kernel(of:)`. Kinds without
    /// a `countFold256` override inherit the scalar reference and pass
    /// trivially; the gate becomes load-bearing the moment a vectorized
    /// override lands (SimdKernel already has one).
    private let allKinds: [KernelKind] = [.scalar, .simd, .neon, .metal, .avx512, .avx2]

    @Test("count-fold is byte-identical to the scalar reference across all kernel kinds")
    func countFoldConformanceAcrossKernels() {
        let fps = countFoldFixture(257)
        let reference = ScalarKernel().countFold256(fps)
        for kind in allKinds {
            let k = PortableKernel.kernel(of: kind)
            #expect(k.countFold256(fps) == reference,
                    "kernel \(kind.rawValue) diverged from the scalar count-fold reference")
        }
    }

    @Test("SIMD count-fold matches scalar across sizes that cross plane boundaries")
    func simdCountFoldMatchesScalarAcrossSizes() {
        let scalar = ScalarKernel()
        let simd = SimdKernel()
        for n in [1, 2, 3, 4, 7, 8, 15, 16, 31, 255, 256, 257, 1000, 4096] {
            // Seed derivation must match the Rust port: n * FNV prime, then the
            // SplitMix64 increment.
            let seed = (UInt64(n) &* 0x0000_0100_0000_01B3) &+ 0x9E3779B97F4A7C15
            let fps = xorshiftFingerprints(initialState: seed, count: n)
            let reference = scalar.countFold256(fps)
            let got = simd.countFold256(fps)
            #expect(got == reference, "SIMD count-fold diverged from scalar at n=\(n)")
            #expect(got.n == UInt32(n))
        }
    }

    @Test("SIMD count-fold of an empty cohort is the empty count-vector")
    func simdCountFoldEmpty() {
        #expect(SimdKernel().countFold256([]) == CountVector256())
    }
}

// MARK: - Top-K behavior

@Suite("PortableKernel top-K")
struct PortableKernelTopKTests {

    @Test("top-K ties break by ascending index")
    func hammingTopKTiesBreakByIndexAscending() {
        let probe = Fingerprint256.zero
        let candidates = [
            Fingerprint256(block0: 0b0001, block1: 0, block2: 0, block3: 0),  // idx 0, d=1
            Fingerprint256(block0: 0b0011, block1: 0, block2: 0, block3: 0),  // idx 1, d=2 (tie)
            Fingerprint256(block0: 0b0111, block1: 0, block2: 0, block3: 0),  // idx 2, d=3
            Fingerprint256(block0: 0, block1: 0b0001, block2: 0, block3: 0),  // idx 3, d=1 (tie)
            Fingerprint256(block0: 0, block1: 0b0011, block2: 0, block3: 0),  // idx 4, d=2 (tie)
            Fingerprint256(block0: 0b1111, block1: 0, block2: 0, block3: 0),  // idx 5, d=4
            Fingerprint256(block0: 0, block1: 0, block2: 0b0001, block3: 0),  // idx 6, d=1 (tie)
            Fingerprint256(block0: 0, block1: 0, block2: 0b0011, block3: 0),  // idx 7, d=2 (tie)
        ]
        let top = ScalarKernel().hammingTopK(probe: probe, candidates: candidates, k: 5)
        #expect(top.count == 5)
        #expect(top[0].index == 0 && top[0].distance == 1)
        #expect(top[1].index == 3 && top[1].distance == 1)
        #expect(top[2].index == 6 && top[2].distance == 1)
        #expect(top[3].index == 1 && top[3].distance == 2)
        #expect(top[4].index == 4 && top[4].distance == 2)
    }

    @Test("heap top-K equals the full-sort prefix")
    func hammingTopKEqualsFullSortPrefix() {
        let kernel = ScalarKernel()
        let candidates = xorshiftFingerprints(initialState: 0xCAFE_BABE_DEAD_BEEF, count: 200)
        let probe = Fingerprint256(block0: 0x123, block1: 0x456, block2: 0x789, block3: 0xABC)

        let viaHeap = kernel.hammingTopK(probe: probe, candidates: candidates, k: 13)

        var scored = candidates.enumerated().map { (idx, fp) in
            (idx, kernel.hammingDistance256(probe, fp))
        }
        scored.sort { a, b in a.1 != b.1 ? a.1 < b.1 : a.0 < b.0 }
        let viaFullSort = Array(scored.prefix(13))

        #expect(viaHeap.map { [$0.index, $0.distance] } == viaFullSort.map { [$0.0, $0.1] },
                "heap diverged from full-sort prefix")
    }

    @Test("top-K with k = 0 returns empty")
    func hammingTopKKZeroReturnsEmpty() {
        let probe = Fingerprint256.zero
        let candidates = [Fingerprint256(block0: 1, block1: 2, block2: 3, block3: 4)]
        #expect(ScalarKernel().hammingTopK(probe: probe, candidates: candidates, k: 0).isEmpty)
    }

    @Test("top-K with k larger than the candidate count returns all candidates")
    func hammingTopKKLargerThanCandidatesReturnsAll() {
        let probe = Fingerprint256.zero
        let candidates = [
            Fingerprint256(block0: 1, block1: 0, block2: 0, block3: 0),
            Fingerprint256(block0: 0, block1: 0, block2: 0, block3: 1),
        ]
        #expect(ScalarKernel().hammingTopK(probe: probe, candidates: candidates, k: 10).count == 2)
    }
}

// MARK: - Cross-kernel bit-identity conformance (cookbook §18.2)

@Suite("PortableKernel cross-kernel bit-identity")
struct PortableKernelConformanceTests {

    @Test("every host-reachable backend matches the scalar reference bit-for-bit")
    func backendsMatchScalarReference() {
        let scalar = ScalarKernel()
        let probe = Fingerprint256(block0: 0xCAFE_BABE, block1: 0xDEAD_BEEF,
                                   block2: 0x0123_4567_89AB_CDEF, block3: 0xFEDC_BA98_7654_3210)
        let candidates = xorshiftFingerprints(initialState: 0x0F1E_2D3C_4B5A_6978, count: 128)
        let foldFixture = countFoldFixture(200)

        let refSingle = candidates.map { scalar.hammingDistance256(probe, $0) }
        let refBatch = scalar.hammingDistanceBatch(probe: probe, candidates: candidates)
        let refTopK = scalar.hammingTopK(probe: probe, candidates: candidates, k: 10)
            .map { [$0.index, $0.distance] }
        let refOr = scalar.orReduce256(candidates)
        let refFold = scalar.countFold256(foldFixture)

        for k in reachableKernels() {
            let kind = k.kind.rawValue
            #expect(candidates.map { k.hammingDistance256(probe, $0) } == refSingle,
                    "hammingDistance256 diverged on \(kind)")
            #expect(k.hammingDistanceBatch(probe: probe, candidates: candidates) == refBatch,
                    "hammingDistanceBatch diverged on \(kind)")
            #expect(k.hammingTopK(probe: probe, candidates: candidates, k: 10)
                        .map { [$0.index, $0.distance] } == refTopK,
                    "hammingTopK diverged on \(kind)")
            #expect(k.orReduce256(candidates) == refOr,
                    "orReduce256 diverged on \(kind)")
            #expect(k.countFold256(foldFixture) == refFold,
                    "countFold256 diverged on \(kind)")
        }
    }

    @Test("floatSimHashProject: valid dim input produces deterministic output (guard does not perturb math)")
    func floatSimHashProjectValidDimIsDeterministic() {
        // Constructs a minimal FloatSimHashPlanes for dim=4 (256 planes × 4 coords = 1024
        // bits = 16 UInt64 words) with a known sign-bit pattern; the scalar reference must be
        // deterministic across calls, and the dim-check guard must not perturb this.
        let dim = 4
        let wordCount = (256 * dim + 63) / 64  // = 16
        // Alternating 0xAA / 0x55 gives a deterministic mix of +1/-1 planes.
        var words = [UInt64]()
        words.reserveCapacity(wordCount)
        for i in 0..<wordCount { words.append(i % 2 == 0 ? 0xAAAA_AAAA_AAAA_AAAA : 0x5555_5555_5555_5555) }
        let planes = FloatSimHashPlanes(dim: dim, signBits: words)
        let vector: [Float] = [1.0, -0.5, 0.25, -0.125]

        let scalar = ScalarKernel()
        let fp1 = scalar.floatSimHashProject(vector: vector, planes: planes)
        let fp2 = scalar.floatSimHashProject(vector: vector, planes: planes)
        #expect(fp1 == fp2, "floatSimHashProject must be deterministic for valid dim inputs")
    }

    @Test
    func orReduceBatchMatchesScalarOnEveryKernel() {
        let batches = [0, 1, 2, 3, 4, 7, 8, 16, 17, 32].map {
            xorshiftFingerprints(initialState: 0xCAFE_BABE, count: $0)
        }
        let reference = ScalarKernel().orReduceBatch(batches: batches)
        for kernel in reachableKernels() {
            let result = kernel.orReduceBatch(batches: batches)
            #expect(result == reference, "orReduceBatch diverged on \(kernel.kind.rawValue)")
            #expect(result == batches.map { kernel.orReduce256($0) },
                    "orReduceBatch differs from individual reductions on \(kernel.kind.rawValue)")
        }
    }

    @Test
    func countFoldBatchMatchesScalarOnEveryKernel() {
        let batches = [0, 1, 2, 3, 4, 7, 8, 16, 17, 32].map {
            xorshiftFingerprints(initialState: 0xCAFE_BABE, count: $0)
        }
        let reference = ScalarKernel().countFoldBatch(batches: batches)
        for kernel in reachableKernels() {
            let result = kernel.countFoldBatch(batches: batches)
            #expect(result == reference, "countFoldBatch diverged on \(kernel.kind.rawValue)")
            #expect(result == batches.map { kernel.countFold256($0) },
                    "countFoldBatch differs from individual folds on \(kernel.kind.rawValue)")
        }
    }

    @Test
    func popcount64MatchesReferenceOnEveryKernel() {
        let values: [UInt64] = [0, 1, .max, 0xAAAA_AAAA_AAAA_AAAA,
                                0x5555_5555_5555_5555, 0x8000_0000_0000_0000]
        for kernel in reachableKernels() {
            for value in values {
                #expect(kernel.popcount64(value) == value.nonzeroBitCount,
                        "popcount64 diverged on \(kernel.kind.rawValue) for \(value)")
            }
        }
    }

    @Test
    func simhashSingleMatchesReferenceOnEveryKernel() {
        let subhashes: [UInt64] = [0, 1, 0xAAAA_AAAA_AAAA_AAAA, 0x8000_0000_0000_0000]
        let families = (0..<4).map {
            HyperplaneFamily.generate(seed: [UInt8](repeating: UInt8($0 + 1), count: 32),
                                      blockIndex: $0, inputBitLength: 64, density: 1.0)
        }
        let blocks = (0..<4).map { SimHash.block(over: [subhashes[$0]], family: families[$0]) }
        let reference = Fingerprint256(block0: blocks[0], block1: blocks[1],
                                       block2: blocks[2], block3: blocks[3])
        let scalar = ScalarKernel().simhashCompute(subhashes: subhashes, families: families)
        #expect(scalar == reference)
        for kernel in reachableKernels() {
            let result = kernel.simhashCompute(subhashes: subhashes, families: families)
            #expect(result == scalar, "simhashCompute diverged on \(kernel.kind.rawValue)")
            #expect(result == reference, "simhashCompute differs from SimHash.block on \(kernel.kind.rawValue)")
        }
    }

    @Test("batched SimHash backends match the scalar reference")
    func simhashBatchMatchesScalarReference() {
        let scalar = ScalarKernel()
        // A dense block-1 family: 64 planes over a single 64-bit input word.
        let seed = [UInt8](repeating: 0x5A, count: 32)
        let family = HyperplaneFamily.generate(seed: seed, blockIndex: 1,
                                                inputBitLength: 64, density: 1.0)
        let inputs: [[UInt64]] = (0..<16).map { [UInt64($0) &* 0x9E3779B97F4A7C15] }
        let reference = scalar.simhashBlockBatch(inputs: inputs, family: family)

        for k in reachableKernels() {
            #expect(k.simhashBlockBatch(inputs: inputs, family: family) == reference,
                    "simhashBlockBatch diverged on \(k.kind.rawValue)")
        }
    }
}

@Suite("PortableKernel count-fold and top-K bounds")
struct PortableKernelBoundsTests {
    @Test("scalar batch count-fold preserves hand-counted vectors")
    func scalarCountFoldBatchMatchesHandCountedVectors() {
        let a = Fingerprint256(block0: 0x8000_0000_0000_0001, block1: 1, block2: 0, block3: 0)
        let b = Fingerprint256(block0: 0x8000_0000_0000_0000, block1: 0, block2: 0,
                               block3: 0x8000_0000_0000_0000)
        let c = Fingerprint256(block0: 1, block1: 1, block2: 0, block3: 0x8000_0000_0000_0000)
        var singleCounts = [UInt32](repeating: 0, count: 256)
        singleCounts[0] = 1
        singleCounts[63] = 1
        singleCounts[64] = 1
        var tripleCounts = [UInt32](repeating: 0, count: 256)
        tripleCounts[0] = 2
        tripleCounts[63] = 2
        tripleCounts[64] = 2
        tripleCounts[255] = 2
        let expected = [
            CountVector256(counts: singleCounts, n: 1),
            CountVector256(counts: [UInt32](repeating: 0, count: 256), n: 0),
            CountVector256(counts: tripleCounts, n: 3),
        ]
        let result = ScalarKernel().countFoldBatch(batches: [[a], [], [a, b, c]])
        // A dropped empty batch changes the output length.
        #expect(result.count == 3)
        // Comparing in order catches swapped batches and wrong per-bit counts.
        #expect(result == expected)
        // This isolates an incorrect member count, including for the empty batch.
        #expect(result.map(\.n) == [1, 0, 3])
    }

    @Test("full count columns equal the cohort size on every kernel")
    func countFoldFullCountColumnEqualsN() {
        let sizes: [(Int, UInt32)] = [(1, 1), (2, 2), (3, 3), (4, 4), (7, 7),
                                      (8, 8), (255, 255), (256, 256), (257, 257)]
        let first = Fingerprint256(block0: 3, block1: 0, block2: 0, block3: 0x8000_0000_0000_0000)
        let rest = Fingerprint256(block0: 1, block1: 0, block2: 0, block3: 0x8000_0000_0000_0000)
        for (size, expectedN) in sizes {
            let cohort = [first] + [Fingerprint256](repeating: rest, count: size - 1)
            var counts = [UInt32](repeating: 0, count: 256)
            counts[0] = expectedN
            counts[1] = 1
            counts[255] = expectedN
            let expected = CountVector256(counts: counts, n: expectedN)
            for kernel in reachableKernels() {
                #expect(kernel.countFold256(cohort) == expected,
                        "single fold on \(kernel.kind.rawValue), n=\(size)")
                #expect(kernel.countFoldBatch(batches: [cohort]) == [expected],
                        "batch fold on \(kernel.kind.rawValue), n=\(size)")
            }
        }
    }

    @Test("top-K with huge k returns all candidates on every kernel")
    func hammingTopKHugeKReturnsAllCandidatesOnEveryKernel() {
        let candidates = [
            Fingerprint256(block0: 7, block1: 0, block2: 0, block3: 0),
            Fingerprint256(block0: 0, block1: 1, block2: 0, block3: 0),
            Fingerprint256(block0: 15, block1: 0, block2: 0, block3: 0),
            Fingerprint256(block0: 0, block1: 0, block2: 3, block3: 0),
        ]
        for kernel in reachableKernels() {
            let hits = kernel.hammingTopK(probe: .zero, candidates: candidates, k: Int.max)
            #expect(hits.map(\.index) == [1, 3, 0, 2], "indexes on \(kernel.kind.rawValue)")
            #expect(hits.map(\.distance) == [1, 2, 3, 4], "distances on \(kernel.kind.rawValue)")
        }
    }
}
