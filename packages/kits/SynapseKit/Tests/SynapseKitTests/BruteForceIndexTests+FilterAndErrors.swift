// BruteForceIndexTests+FilterAndErrors.swift
//
// BruteForceIndex: the model-ID filter, errors and empty results. The suite:
// BruteForceIndexTests.swift. Fixtures: SynapseKitTestSupport+IndexBruteForce.swift and SynapseKitTestSupport+IndexKeys.swift.

import Testing
import Foundation
import EngramLib
@testable import SynapseKit

extension BruteForceIndexTests {
    // MARK: — Model-partition filter

    /// Filter by modelID restricts the scan to that model's slots.
    @Test func modelIDFilterRestrictsScan() async throws {
        let index = BruteForceIndex()
        // Add two items under different models.
        try await index.add(
            key: key("item-a", modelID: "model-a"),
            vector: binaryPayload(Engram(blocks: 0, 0, 0, 0))
        )
        try await index.add(
            key: key("item-b", modelID: "model-b"),
            vector: binaryPayload(Engram(blocks: 0xFF, 0, 0, 0))
        )

        let filter = MetadataFilter.exact(modelID: "model-a", modelVersion: "1")
        let hits = try await index.search(
            probe: binaryPayload(zeroEngram),
            metric: .hamming,
            k: 10,
            filter: filter
        )
        // Only model-a should appear.
        #expect(hits.count == 1)
        #expect(hits[0].key.itemID == "item-a")
    }

    /// Filter for absent modelID returns empty.
    @Test func absentModelIDFilterReturnsEmpty() async throws {
        let index = BruteForceIndex()
        try await index.add(
            key: key("item-a", modelID: "model-a"),
            vector: binaryPayload(Engram(blocks: 0, 0, 0, 0))
        )
        let filter = MetadataFilter(modelID: "no-such-model")
        let hits = try await index.search(
            probe: binaryPayload(zeroEngram),
            metric: .hamming,
            k: 10,
            filter: filter
        )
        #expect(hits.isEmpty)
    }

    // MARK: — Error cases

    /// Non-binary probe throws invalidPayload.
    @Test func nonBinaryProbeThrows() async throws {
        let index = BruteForceIndex()
        let floatProbe = VectorPayload(floats: [1.0, 2.0])
        do {
            _ = try await index.search(
                probe: floatProbe,
                metric: .hamming,
                k: 1,
                filter: nil
            )
            Issue.record("Expected invalidPayload but search succeeded")
        } catch SynapseKitError.invalidPayload { /* expected */ }
    }

    /// Float metric throws invalidPayload.
    @Test func floatMetricThrows() async throws {
        let index = BruteForceIndex()
        try await index.add(
            key: key("item-1"),
            vector: binaryPayload(Engram(blocks: 0, 0, 0, 0))
        )
        do {
            _ = try await index.search(
                probe: binaryPayload(zeroEngram),
                metric: .cosine,
                k: 1,
                filter: nil
            )
            Issue.record("Expected invalidPayload but search succeeded")
        } catch SynapseKitError.invalidPayload { /* expected */ }
    }

    /// Empty index returns empty results.
    @Test func emptyIndexReturnsEmpty() async throws {
        let index = BruteForceIndex()
        let hits = try await index.search(
            probe: binaryPayload(zeroEngram),
            metric: .hamming,
            k: 5,
            filter: nil
        )
        #expect(hits.isEmpty)
    }

    /// k=0 returns empty without error.
    @Test func kZeroReturnsEmpty() async throws {
        let index = BruteForceIndex()
        try await index.add(
            key: key("item-1"),
            vector: binaryPayload(Engram(blocks: 0, 0, 0, 0))
        )
        let hits = try await index.search(
            probe: binaryPayload(zeroEngram),
            metric: .hamming,
            k: 0,
            filter: nil
        )
        #expect(hits.isEmpty)
    }
}
