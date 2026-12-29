// MIHIndexHeapCapacityTests.swift
//
// MIHIndex top-k heap capacity.

import Testing
import Foundation
import EngramLib
@testable import SynapseKit

@Suite("MIHIndex heap capacity")
struct MIHIndexHeapCapacityTests {
    private func populate(_ index: MIHIndex) async throws {
        try await index.add(key: key("item-a"), vector: payload(b0: 7))
        try await index.add(key: key("item-b"), vector: payload(b0: 0, b1: 1))
        try await index.add(key: key("item-c"), vector: payload(b0: 0, b2: 31))
        try await index.add(key: key("item-d"), vector: payload(b0: 0, b3: 3))
    }

    @Test func kMax_knn_returnsWholePopulationInOrder() async throws {
        let index = MIHIndex(bandCount: .m4)
        try await populate(index)
        let hits = try await index.search(probe: zeroPayload, metric: .hamming, k: Int.max, filter: nil)

        #expect(hits.map(\.key.itemID) == ["item-b", "item-d", "item-a", "item-c"])
        #expect(hits.map(\.hammingDistance) == [1, 2, 3, 5])
    }

    @Test func kMax_bruteScan_returnsWholePopulationInOrder() async throws {
        let index = MIHIndex(bandCount: .m4, maskBudget: 1)
        try await populate(index)
        let hits = try await index.search(probe: zeroPayload, metric: .hamming, k: Int.max, filter: nil)

        #expect(hits.map(\.key.itemID) == ["item-b", "item-d", "item-a", "item-c"])
        #expect(hits.map(\.hammingDistance) == [1, 2, 3, 5])
    }

    @Test func ordinaryK_belowPopulation_unchanged() async throws {
        for index in [MIHIndex(bandCount: .m4), MIHIndex(bandCount: .m4, maskBudget: 1)] {
            try await populate(index)
            let hits = try await index.search(probe: zeroPayload, metric: .hamming, k: 2, filter: nil)

            #expect(hits.map(\.key.itemID) == ["item-b", "item-d"])
            #expect(hits.map(\.hammingDistance) == [1, 2])
        }
    }
}
