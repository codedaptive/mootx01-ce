// FloatSimHashKernelEquivalenceTests.swift
//
// Proof: the SubstrateKernel dispatch op `floatSimHashProject`
// (scalar reference) reproduces the SubstrateML `FloatSimHash.project` oracle
// EXACTLY, for the same seed + vector, via planes materialized by
// `FloatSimHash.planes`. This is the bit-identity gate for the kernel dispatch
// path (SUBSTRATEKERNEL_SPEC § 5.4): generate-then-apply must equal the
// per-vector oracle, which looks up or generates planes.
//
// Because `FloatSimHash.project` is conformance-gated, equality with the
// oracle makes the scalar kernel path bit-identical transitively.
//
// `FloatSimHash.project` selects the platform kernel once per process, its only
// Intellectus emission. One non-empty test per seed calls checkScalarKernel,
// which selects under GlobalTestLock in shared mode, then sweeps dimensions
// serially and unlocked without holding up exclusive sink tests. Swift Testing
// can run seed tests concurrently. The empty-input test keeps a shared body.

import Testing
import SubstrateTypes
import SubstrateKernel
@testable import SubstrateML

/// Forces FloatSimHash's one-time kernel selection (its only Intellectus emission)
/// under the shared lock, so the rest of the test can run unlocked.
private func selectFloatSimHashKernel() async {
    await GlobalTestLock.shared.withSharedLock {
        _ = FloatSimHash.project(vector: [1], seed: 0)
    }
}

@Suite struct FloatSimHashKernelEquivalenceTests {

    private static let seeds: [UInt64] = [0, 1, 0x4644_435F_5631_5F50, 0xDEAD_BEEF_CAFE_F00D]

    /// Scalar kernel equivalence with seed zero.
    @Test func scalarKernelMatchesOracleSeedZero() async {
        // slow: intrinsic work (S-343): this seed’s dims [1, 8, 256, 384, 768] each run through FloatSimHash.planes and the scalar kernel,
        // compared with the FloatSimHash.project oracle, which looks up or generates planes. The dims are the asserted twin set (R-14).
        await Self.checkScalarKernel(seed: Self.seeds[0])
    }

    /// Scalar kernel equivalence with seed one.
    @Test func scalarKernelMatchesOracleSeedOne() async {
        // slow: intrinsic work (S-343): this seed’s dims [1, 8, 256, 384, 768] each run through FloatSimHash.planes and the scalar kernel,
        // compared with the FloatSimHash.project oracle, which looks up or generates planes. The dims are the asserted twin set (R-14).
        await Self.checkScalarKernel(seed: Self.seeds[1])
    }

    /// Scalar kernel equivalence with the ASCII-tagged seed 0x4644_435F_5631_5F50.
    @Test func scalarKernelMatchesOracleSeedAsciiTag() async {
        // slow: intrinsic work (S-343): this seed’s dims [1, 8, 256, 384, 768] each run through FloatSimHash.planes and the scalar kernel,
        // compared with the FloatSimHash.project oracle, which looks up or generates planes. The dims are the asserted twin set (R-14).
        await Self.checkScalarKernel(seed: Self.seeds[2])
    }

    /// Scalar kernel equivalence with seed 0xDEAD_BEEF_CAFE_F00D.
    @Test func scalarKernelMatchesOracleSeedDeadBeef() async {
        // slow: intrinsic work (S-343): this seed’s dims [1, 8, 256, 384, 768] each run through FloatSimHash.planes and the scalar kernel,
        // compared with the FloatSimHash.project oracle, which looks up or generates planes. The dims are the asserted twin set (R-14).
        await Self.checkScalarKernel(seed: Self.seeds[3])
    }

    /// Checks scalar kernel equivalence for one seed; Swift Testing runs one
    /// test per seed. The scalar op fed `FloatSimHash.planes(seed:dim:)` must
    /// produce the identical `Fingerprint256` as `FloatSimHash.project`.
    /// Sign-mixed vectors put sums near zero, where reordered reductions could
    /// flip a bit. After locked kernel selection, checkScalarKernel sweeps
    /// dimensions serially and compares each projection with its oracle.
    private static func checkScalarKernel(seed: UInt64) async {
        await selectFloatSimHashKernel()
        let kernel = ScalarKernel()
        let dims = [1, 8, 256, 384, 768]
        for dim in dims {
            let v = (0..<dim).map { i -> Float in Float((i * 31) % 13) - 6.0 }
            let expected = FloatSimHash.project(vector: v, seed: seed)
            let planes = FloatSimHash.planes(seed: seed, dim: dim)
            let got = kernel.floatSimHashProject(vector: v, planes: planes)
            #expect(got == expected, "mismatch at seed=\(seed) dim=\(dim)")
        }
    }

    /// Empty input projects to the zero fingerprint on both paths.
    @Test func emptyVectorProjectsToZero() async {
        // An empty vector returns before kernel selection and cannot emit; this
        // short test keeps its whole body under the shared lock.
        await GlobalTestLock.shared.withSharedLock {
            let kernel = ScalarKernel()
            let planes = FloatSimHash.planes(seed: 1, dim: 0)
            let got = kernel.floatSimHashProject(vector: [], planes: planes)
            #expect(got == FloatSimHash.project(vector: [], seed: 1))
            #expect(got == .zero)
        }
    }
}
