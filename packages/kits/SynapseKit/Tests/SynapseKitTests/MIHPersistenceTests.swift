// MIHPersistenceTests.swift
//
// MIHIndex rebuilt from a reopened .vec sidecar gives the same results. More
// reopen cases: MIHPersistenceTests+ReopenGates.swift. Suite fixtures:
// MIHPersistenceTests+Fixtures.swift. MIH fixtures: SynapseKitTestSupport+IndexMIH.swift and SynapseKitTestSupport+IndexKeys.swift.

import Testing
import Foundation
import EngramLib
@testable import SynapseKit

// MARK: - Suite 7: SQLite-backed persistence (real on-disk .vec sidecar)

/// Persistence tests run on a real on-disk file,
/// NOT InMemory. Verifies: build → reopen → MIH results identical.
///
/// The test writes a .vec sidecar via ResidentArrayStore, reopens it,
/// rebuilds MIHIndex from the loaded ResidentVectorArray, then asserts
/// that search results are identical across the reopen boundary.
@Suite("MIHIndex SQLite-backed persistence", .serialized, .scratchDirectory)
struct MIHPersistenceTests {
    @Test func writeThenReopenProducesIdenticalResults() async throws {
        let url = tmpURL()

        let e1 = Engram(blocks: 0,   0, 0, 0)  // dist=0
        let e2 = Engram(blocks: 1,   0, 0, 0)  // dist=1
        let e3 = Engram(blocks: 3,   0, 0, 0)  // dist=2
        let e4 = Engram(blocks: 0xFF,0, 0, 0)  // dist=8
        let records: [(VectorRecordKey, [UInt8])] = [
            (key("item-1"), e1.wireBytes),
            (key("item-2"), e2.wireBytes),
            (key("item-3"), e3.wireBytes),
            (key("item-4"), e4.wireBytes),
        ]

        // --- Session 1: write and search ---
        let store1 = ResidentArrayStore(sidecarURL: url)
        for (k, bytes) in records {
            try await store1.append(key: k, bytes: bytes)
        }
        let snap1 = await store1.snapshot()

        let mih1 = MIHIndex(bandCount: .m4)
        await mih1.build(from: snap1)
        let hitsBeforeClose = try await mih1.search(
            probe: zeroPayload, metric: .hamming, k: 3, filter: nil)

        // --- Session 2: reopen from the .vec sidecar ---
        let store2 = ResidentArrayStore(sidecarURL: url)
        try await store2.load()
        let snap2 = await store2.snapshot()

        let mih2 = MIHIndex(bandCount: .m4)
        await mih2.build(from: snap2)
        let hitsAfterReopen = try await mih2.search(
            probe: zeroPayload, metric: .hamming, k: 3, filter: nil)

        assertHitsIdentical(hitsBeforeClose, hitsAfterReopen,
                            context: "persistence-reopen")
    }

    @Test func persistenceReopenEqualsBruteForce() async throws {
        // After reopen, MIH results should still match BruteForce on the
        // same data. This confirms the .vec round-trip doesn't corrupt codes.
        // Uses near data so the stopping rule fires early (tractable).
        let url = tmpURL()

        var state: UInt64 = 0xCAFEBABEDEADBEEF
        let probeE = Engram(blocks: xorshift64(&state), xorshift64(&state),
                            xorshift64(&state), xorshift64(&state))
        let probe = VectorPayload(engram: probeE)
        let n = 40, k = 10
        // k near items within 8 bits of probe, rest random.
        var nearRecords: [(key: VectorRecordKey, payload: VectorPayload)] = []
        for i in 0..<k {
            let flip = UInt64(1) << (xorshift64(&state) % 8)
            let b0 = probeE.block0 ^ flip
            nearRecords.append((
                key: VectorRecordKey(itemID: "near-\(String(format: "%04d", i))",
                                     vectorIndex: 0, modelID: "model-a", modelVersion: "1"),
                payload: VectorPayload(engram: Engram(blocks: b0, probeE.block1,
                                                     probeE.block2, probeE.block3))
            ))
        }
        let farRecords = randomPayloads(count: n - k, seed: xorshift64(&state))
        let allRecords = nearRecords + farRecords

        // Write to sidecar.
        let store = ResidentArrayStore(sidecarURL: url)
        for r in allRecords { try await store.append(key: r.key, bytes: r.payload.bytes) }

        // Reopen and build MIH.
        let store2 = ResidentArrayStore(sidecarURL: url)
        try await store2.load()
        let snap = await store2.snapshot()

        let mih = MIHIndex(bandCount: .m8)
        await mih.build(from: snap)
        let mihHits = try await mih.search(probe: probe, metric: .hamming, k: k, filter: nil)

        // Build BruteForce from the same add() calls (not from sidecar).
        let brute = BruteForceIndex()
        for r in allRecords { try await brute.add(key: r.key, vector: r.payload) }
        let bruteHits = try await brute.search(probe: probe, metric: .hamming, k: k, filter: nil)

        assertHitsIdentical(mihHits, bruteHits, context: "persistence-vs-brute")
    }
}
