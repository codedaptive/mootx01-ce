// MIHPersistenceTests+ReopenGates.swift
//
// MIHPersistenceTests: tombstones and every band count after a sidecar reopen.
// The suite: MIHPersistenceTests.swift.

import Testing
import Foundation
import EngramLib
@testable import SynapseKit

extension MIHPersistenceTests {
    @Test func tombstonedRecordAbsentAfterPersistenceReopen() async throws {
        let url = tmpURL()

        let store = ResidentArrayStore(sidecarURL: url)
        let kA = key("item-a")
        let kB = key("item-b")
        try await store.append(key: kA, bytes: Engram(blocks: 0, 0, 0, 0).wireBytes)
        try await store.append(key: kB, bytes: Engram(blocks: 1, 0, 0, 0).wireBytes)
        try await store.tombstone(key: kA)

        // Reopen.
        let store2 = ResidentArrayStore(sidecarURL: url)
        try await store2.load()
        let snap = await store2.snapshot()

        let mih = MIHIndex(bandCount: .m4)
        await mih.build(from: snap)
        let hits = try await mih.search(probe: zeroPayload, metric: .hamming, k: 10, filter: nil)

        // Only item-b (dist=1) should appear; item-a is tombstoned.
        #expect(hits.count == 1)
        #expect(hits[0].key.itemID == "item-b")
    }

    @Test func multipleM_valuesProduceSameResultsAfterReopen() async throws {
        // Uses near data (probe + small flips) so the stopping rule fires
        // quickly for all m values including m=4 (sub_bits=64).
        let url = tmpURL()

        var state: UInt64 = 0x9999999999999999
        let probeE = Engram(blocks: xorshift64(&state), xorshift64(&state),
                            xorshift64(&state), xorshift64(&state))
        let probe = VectorPayload(engram: probeE)
        let n = 30, k = 8

        // k near items + n-k random.
        var allRecords: [(key: VectorRecordKey, payload: VectorPayload)] = []
        for i in 0..<k {
            let flip = UInt64(1) << (xorshift64(&state) % 8)
            allRecords.append((
                key: VectorRecordKey(itemID: "near-\(String(format: "%04d", i))",
                                     vectorIndex: 0, modelID: "model-a", modelVersion: "1"),
                payload: VectorPayload(engram: Engram(blocks: probeE.block0 ^ flip,
                                                     probeE.block1, probeE.block2, probeE.block3))
            ))
        }
        let far = randomPayloads(count: n - k, seed: xorshift64(&state))
        allRecords += far

        // Write sidecar once.
        let store = ResidentArrayStore(sidecarURL: url)
        for r in allRecords { try await store.append(key: r.key, bytes: r.payload.bytes) }

        // For each m value, reopen and confirm against BruteForce.
        let brute = BruteForceIndex()
        for r in allRecords { try await brute.add(key: r.key, vector: r.payload) }
        let bruteHits = try await brute.search(probe: probe, metric: .hamming, k: k, filter: nil)

        for bandCount in [MIHBandCount.m4, .m8, .m16, .m32] {
            let storeN = ResidentArrayStore(sidecarURL: url)
            try await storeN.load()
            let snap = await storeN.snapshot()
            let mih = MIHIndex(bandCount: bandCount)
            await mih.build(from: snap)
            let mihHits = try await mih.search(probe: probe, metric: .hamming, k: k, filter: nil)
            assertHitsIdentical(mihHits, bruteHits,
                                context: "persistence-m\(bandCount.rawValue)")
        }
    }
}
