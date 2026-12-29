// MIHEnumerationBudgetGuardTests.swift
//
// MIHIndex enumeration budget guard. MIH fixtures: SynapseKitTestSupport+IndexMIH.swift and SynapseKitTestSupport+IndexKeys.swift.

import Testing
import Foundation
import EngramLib
@testable import SynapseKit

// MARK: - Suite 9: Enumeration-budget guard — deep-k random probes (m=4, small n)

/// Gate for the enumeration-budget guard. Without the guard, a deep-k random
/// probe with m=4 on any non-trivial n would attempt C(64,~30) ≈ 1.6×10^18 mask
/// evaluations and hang. With it, such queries fall back to the brute scan and
/// complete in O(n), returning results identical to BruteForce.
@Suite("MIH enumeration-budget guard — deep-k random probes", .serialized, .scratchDirectory)
struct MIHEnumerationBudgetGuardTests {
    /// n=300, m=4, k=10. All probes are uniformly random (no planted near items).
    /// Before the guard this shape hangs for hours. After the guard, the engine
    /// falls back to brute scan and returns exact results that match BruteForce.
    // slow: n=300, m=4 and 10 asserted random probes; ~0.9 s alone (serial runs, 2026-11-05, debug build).
    @Test func deepK_random_m4_n300_equalsbruteforce() async throws {
        let n = 300
        let k = 10
        var state: UInt64 = 0x1A2B3C4D5E6F0011

        // Build corpus — purely random 256-bit codes, no planted near items.
        var corpus: [(key: VectorRecordKey, payload: VectorPayload)] = []
        for i in 0..<n {
            let b0 = xorshift64(&state)
            let b1 = xorshift64(&state)
            let b2 = xorshift64(&state)
            let b3 = xorshift64(&state)
            corpus.append((
                key: VectorRecordKey(itemID: "item-\(String(format: "%06d", i))",
                                     vectorIndex: 0, modelID: "model-a", modelVersion: "1"),
                payload: VectorPayload(engram: Engram(blocks: b0, b1, b2, b3))
            ))
        }

        // Build MIH (m=4) and BruteForce from the same corpus.
        let mih   = MIHIndex(bandCount: .m4)
        let brute = BruteForceIndex()
        for r in corpus {
            try await mih.add(key: r.key, vector: r.payload)
            try await brute.add(key: r.key, vector: r.payload)
        }

        // Run 10 random probes; the guard triggers fallback on each of them.
        for i in 0..<10 {
            let pb0 = xorshift64(&state)
            let pb1 = xorshift64(&state)
            let pb2 = xorshift64(&state)
            let pb3 = xorshift64(&state)
            let probe = VectorPayload(engram: Engram(blocks: pb0, pb1, pb2, pb3))

            let mihHits   = try await mih.search(probe: probe, metric: .hamming, k: k, filter: nil)
            let bruteHits = try await brute.search(probe: probe, metric: .hamming, k: k, filter: nil)
            assertHitsIdentical(mihHits, bruteHits, context: "deepK-random-m4-n300 probe[\(i)]")
        }
    }

    /// Verify that a forced-fallback (maskBudget=1) produces the same results
    /// as BruteForce. This is the unit assertion for the bruteScan code path:
    /// even with an impossibly tight budget the output must be exact.
    @Test func forcedFallback_equalsbruteforce() async throws {
        // maskBudget=1 means: fall back on the very first radius that has any
        // non-trivial band work. Since the projection for rho=0 is m*1=4 > 1,
        // fallback fires immediately for any non-zero probe distance.
        let mih   = MIHIndex(bandCount: .m4, maskBudget: 1)
        let brute = BruteForceIndex()

        var state: UInt64 = 0xFEDCBA9876543210
        let n = 50
        for i in 0..<n {
            let b0 = xorshift64(&state)
            let b1 = xorshift64(&state)
            let b2 = xorshift64(&state)
            let b3 = xorshift64(&state)
            let p = VectorPayload(engram: Engram(blocks: b0, b1, b2, b3))
            let k = VectorRecordKey(itemID: "item-\(String(format: "%04d", i))",
                                    vectorIndex: 0, modelID: "model-a", modelVersion: "1")
            try await mih.add(key: k, vector: p)
            try await brute.add(key: k, vector: p)
        }

        // 5 random probes — all fall back immediately.
        for i in 0..<5 {
            let pb0 = xorshift64(&state)
            let pb1 = xorshift64(&state)
            let pb2 = xorshift64(&state)
            let pb3 = xorshift64(&state)
            let probe = VectorPayload(engram: Engram(blocks: pb0, pb1, pb2, pb3))
            let mihHits   = try await mih.search(probe: probe, metric: .hamming, k: 10, filter: nil)
            let bruteHits = try await brute.search(probe: probe, metric: .hamming, k: 10, filter: nil)
            assertHitsIdentical(mihHits, bruteHits, context: "forced-fallback probe[\(i)]")
        }
    }
}
