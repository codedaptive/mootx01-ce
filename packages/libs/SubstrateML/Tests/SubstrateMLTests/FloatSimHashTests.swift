// FloatSimHashTests.swift
//
// FloatSimHash random-hyperplane projection per cookbook § 8.6.
// Test suite for Sources/SubstrateML/FloatSimHash.swift. The similarity
// tests use fixed deterministic input vectors (no unseeded RNG) so results
// are reproducible.
//
// FloatSimHash.project selects the platform kernel on its first call in the
// process, and kernel selection emits through Intellectus. Every test here
// takes GlobalTestLock in shared mode, so a test that holds a capturing sink
// (VizGraphSignalsTests) never receives that emission.

import Foundation
import Testing
import SubstrateTypes
@testable import SubstrateML

@Suite("FloatSimHash projection")
struct FloatSimHashTests {

    /// Hamming distance over the 256 bits.
    private func hamming(_ a: Fingerprint256, _ b: Fingerprint256) -> Int {
        (a.block0 ^ b.block0).nonzeroBitCount
            + (a.block1 ^ b.block1).nonzeroBitCount
            + (a.block2 ^ b.block2).nonzeroBitCount
            + (a.block3 ^ b.block3).nonzeroBitCount
    }

    private func hex(_ fp: Fingerprint256) -> String {
        [fp.block0, fp.block1, fp.block2, fp.block3]
            .map { String(format: "%016llx", $0) }.joined(separator: "_")
    }

    @Test func pinnedHexVectors() async {
        await GlobalTestLock.shared.withSharedLock {
            // Small integers keep every ±1 dot product exact in Float, avoiding rounding-dependent bits.
            // These pinned outputs are also the Rust port's parity vectors.
            let a: [Float] = (0..<384).map { Float(($0 * 7 + 3) % 11) - 5 }
            let b: [Float] = (0..<7).map { Float(($0 * 7 + 3) % 11) - 5 }
            #expect(hex(FloatSimHash.project(vector: a, seed: 0xDEAD_BEEF)) ==
                    "dcfeb9e2f19f78df_3946b2b0518558e0_4efe03c6773f7f60_2d10ed3979422d99")
            #expect(hex(FloatSimHash.project(vector: b, seed: 0x42)) ==
                    "4e0fa6402544e1fc_94efb685a0323c7b_4ea784b5ad7c612f_5ec10b312d558f68")
        }
    }

    @Test("same input + seed produces the same fingerprint")
    func deterministic() async {
        // project() selects the platform kernel, which emits — hold GlobalTestLock shared.
        await GlobalTestLock.shared.withSharedLock {
            let v: [Float] = (0..<384).map { Float($0) / 384.0 - 0.5 }
            let fp1 = FloatSimHash.project(vector: v, seed: 0xDEAD_BEEF)
            let fp2 = FloatSimHash.project(vector: v, seed: 0xDEAD_BEEF)
            #expect(fp1 == fp2, "same input + seed must produce same fingerprint")
        }
    }

    @Test("different seeds produce different fingerprints")
    func seedAffectsOutput() async {
        // project() selects the platform kernel, which emits — hold GlobalTestLock shared.
        await GlobalTestLock.shared.withSharedLock {
            let v: [Float] = (0..<384).map { Float($0) / 384.0 - 0.5 }
            let fp1 = FloatSimHash.project(vector: v, seed: 0x01)
            let fp2 = FloatSimHash.project(vector: v, seed: 0x02)
            #expect(fp1 != fp2, "different seeds should produce different fingerprints")
        }
    }

    @Test("empty vector returns the zero fingerprint")
    func emptyVectorReturnsZero() async {
        // An empty vector returns before kernel selection, so this call does not emit
        // itself. It takes the shared lock like the rest of the suite, so the suite
        // follows one rule.
        await GlobalTestLock.shared.withSharedLock {
            let fp = FloatSimHash.project(vector: [], seed: 0x42)
            #expect(fp == Fingerprint256(block0: 0, block1: 0, block2: 0, block3: 0))
        }
    }

    @Test("a small perturbation preserves most bits")
    func similarVectorsClose() async {
        // project() selects the platform kernel, which emits — hold GlobalTestLock shared.
        await GlobalTestLock.shared.withSharedLock {
            // Fixed deterministic inputs: two
            // vectors that differ only slightly should produce
            // fingerprints with low Hamming distance.
            let base: [Float] = (0..<384).map { Float(($0 * 17 + 3) % 200) / 100.0 - 1.0 }
            var perturbed = base
            for i in 0..<10 { perturbed[i] += 0.01 }
            let fp1 = FloatSimHash.project(vector: base, seed: 0xCAFE)
            let fp2 = FloatSimHash.project(vector: perturbed, seed: 0xCAFE)
            let d = hamming(fp1, fp2)
            #expect(d < 32, "small perturbation should preserve most bits; got \(d)")
        }
    }

    @Test("unrelated vectors have meaningful Hamming separation")
    func orthogonalVectorsFarApart() async {
        // project() selects the platform kernel, which emits — hold GlobalTestLock shared.
        await GlobalTestLock.shared.withSharedLock {
            // Two deterministically-generated different vectors should
            // differ on roughly half the bits (~128 of 256).
            let v1: [Float] = (0..<384).map { Float(($0 * 13 + 7) % 200) / 100.0 - 1.0 }
            let v2: [Float] = (0..<384).map { Float(($0 * 29 + 11) % 200) / 100.0 - 1.0 }
            let fp1 = FloatSimHash.project(vector: v1, seed: 0xABCD)
            let fp2 = FloatSimHash.project(vector: v2, seed: 0xABCD)
            let d = hamming(fp1, fp2)
            #expect(d > 80, "unrelated vectors should have meaningful Hamming separation; got \(d)")
            #expect(d < 180, "unrelated vectors shouldn't be near-inverse; got \(d)")
        }
    }
}
