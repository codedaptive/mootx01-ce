// MIHFilterTests.swift
//
// MIHIndex model-ID filter. MIH fixtures: SynapseKitTestSupport+IndexMIH.swift and SynapseKitTestSupport+IndexKeys.swift.

import Testing
import Foundation
import EngramLib
@testable import SynapseKit

// MARK: - Suite 5: Model-partition filter

@Suite("MIHIndex metadata filter", .serialized, .scratchDirectory)
struct MIHFilterTests {
    @Test func modelIDFilterRestrictsScan() async throws {
        let mih = MIHIndex(bandCount: .m4)
        let kA = VectorRecordKey(itemID: "item-a", vectorIndex: 0,
                                 modelID: "model-a", modelVersion: "1")
        let kB = VectorRecordKey(itemID: "item-b", vectorIndex: 0,
                                 modelID: "model-b", modelVersion: "1")
        try await mih.add(key: kA, vector: payload(b0: 0))
        try await mih.add(key: kB, vector: payload(b0: 0xFF))

        let filter = MetadataFilter.exact(modelID: "model-a", modelVersion: "1")
        let hits = try await mih.search(probe: zeroPayload, metric: .hamming, k: 10, filter: filter)

        #expect(hits.count == 1)
        #expect(hits[0].key.itemID == "item-a")
    }

    @Test func absentModelIDFilterReturnsEmpty() async throws {
        let mih = MIHIndex(bandCount: .m4)
        try await mih.add(key: key("item-a", modelID: "model-a"),
                          vector: payload(b0: 0))
        let filter = MetadataFilter(modelID: "no-such-model")
        let hits = try await mih.search(probe: zeroPayload, metric: .hamming, k: 10, filter: filter)
        #expect(hits.isEmpty)
    }

    @Test func filterGateEqualsUnfilteredBruteForce() async throws {
        // Filter removes model-b. MIH with filter should equal BruteForce
        // that was never given model-b records.
        let mih   = MIHIndex(bandCount: .m4)
        let brute = BruteForceIndex()

        let kA = VectorRecordKey(itemID: "item-a", vectorIndex: 0,
                                 modelID: "model-a", modelVersion: "1")
        let kB = VectorRecordKey(itemID: "item-b", vectorIndex: 0,
                                 modelID: "model-b", modelVersion: "1")
        let kC = VectorRecordKey(itemID: "item-c", vectorIndex: 0,
                                 modelID: "model-a", modelVersion: "1")

        try await mih.add(key: kA, vector: payload(b0: 1))
        try await mih.add(key: kB, vector: payload(b0: 0))  // model-b — filtered out
        try await mih.add(key: kC, vector: payload(b0: 3))

        // BruteForce only has model-a records.
        try await brute.add(key: kA, vector: payload(b0: 1))
        try await brute.add(key: kC, vector: payload(b0: 3))

        let filter = MetadataFilter(modelID: "model-a")
        let mihHits   = try await mih.search(probe: zeroPayload, metric: .hamming, k: 5, filter: filter)
        let bruteHits = try await brute.search(probe: zeroPayload, metric: .hamming, k: 5, filter: nil)
        assertHitsIdentical(mihHits, bruteHits, context: "filter-gate-model-a")
    }
}
