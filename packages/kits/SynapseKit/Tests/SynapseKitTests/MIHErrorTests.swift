// MIHErrorTests.swift
//
// MIHIndex errors and empty results. MIH fixtures: SynapseKitTestSupport+IndexMIH.swift and SynapseKitTestSupport+IndexKeys.swift.

import Testing
import Foundation
import EngramLib
@testable import SynapseKit

// MARK: - Suite 6: Error cases

@Suite("MIHIndex error cases", .serialized, .scratchDirectory)
struct MIHErrorTests {
    @Test func nonBinaryProbeThrows() async throws {
        let mih = MIHIndex(bandCount: .m4)
        try await mih.add(key: key("item-1"), vector: payload(b0: 0))
        do {
            _ = try await mih.search(probe: VectorPayload(floats: [1.0, 2.0]),
                                     metric: .hamming, k: 1, filter: nil)
            Issue.record("Expected invalidPayload but search succeeded")
        } catch SynapseKitError.invalidPayload { /* expected */ }
    }

    @Test func floatMetricThrows() async throws {
        let mih = MIHIndex(bandCount: .m4)
        try await mih.add(key: key("item-1"), vector: payload(b0: 0))
        do {
            _ = try await mih.search(probe: zeroPayload, metric: .cosine, k: 1, filter: nil)
            Issue.record("Expected invalidPayload but search succeeded")
        } catch SynapseKitError.invalidPayload { /* expected */ }
    }

    @Test func kZeroReturnsEmpty() async throws {
        let mih = MIHIndex(bandCount: .m4)
        try await mih.add(key: key("item-1"), vector: payload(b0: 0))
        let hits = try await mih.search(probe: zeroPayload, metric: .hamming, k: 0, filter: nil)
        #expect(hits.isEmpty)
    }

    @Test func emptyIndexReturnsEmpty() async throws {
        let mih = MIHIndex(bandCount: .m4)
        let hits = try await mih.search(probe: zeroPayload, metric: .hamming, k: 5, filter: nil)
        #expect(hits.isEmpty)
    }

    @Test func nonBinaryAddThrows() async throws {
        let mih = MIHIndex(bandCount: .m4)
        do {
            try await mih.add(key: key("item-1"), vector: VectorPayload(floats: [1.0, 2.0]))
            Issue.record("Expected invalidPayload but add succeeded")
        } catch SynapseKitError.invalidPayload { /* expected */ }
    }

    @Test func removeAbsentKeyIsNoOp() async throws {
        let mih = MIHIndex(bandCount: .m4)
        try await mih.add(key: key("item-1"), vector: payload(b0: 0))
        // Removing a non-existent key should not throw.
        try await mih.remove(key: key("item-nonexistent"))
        let hits = try await mih.search(probe: zeroPayload, metric: .hamming, k: 1, filter: nil)
        // item-1 should still be there.
        #expect(hits.count == 1)
        #expect(hits[0].key.itemID == "item-1")
    }
}
