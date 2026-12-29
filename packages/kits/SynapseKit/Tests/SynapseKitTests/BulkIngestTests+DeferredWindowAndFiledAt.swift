// BulkIngestTests+DeferredWindowAndFiledAt.swift
//
// BulkIngestTests: one item ID twice in a deferred window, deferred revisions publish only the final
// model version, and filedAt keeps millisecond precision through SQLite. The suite:
// BulkIngestTests.swift; its helpers: BulkIngestTests+Fixtures.swift.

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
@testable import SynapseKit

extension BulkIngestTests {
    // ── Same-itemID survival via the deferred path──────────────

    /// Two binary vectors sharing the same itemID but different vectorIndex
    /// must both survive and be retrievable when added through the deferred
    /// (beginDeferredIndex / publishResidentIndex) code path.
    ///
    /// This gates same-itemID handling through `mergeBatchIntoSnapshot`,
    /// which is the merge engine the deferred path uses.
    @Test func deferredWindowSameItemIDBothSurvive() async throws {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let store = VectorStore(storage: storage, sidecarURL: nil)
        let now = Date(timeIntervalSince1970: 1_700_000_000)

        try await store.beginDeferredIndex()

        // Two distinct vectors under the same itemID, different vectorIndex.
        // vec0 = all-zeros → distance 0 to zero probe
        // vec1 = 1 bit set → distance 1 to zero probe
        let batch: [VectorPayloadInput] = [
            VectorPayloadInput(itemID: "shared-item", vectorIndex: 0,
                               payload: VectorPayload(engram: Engram(blocks: 0, 0, 0, 0)),
                               modelID: "test-model", modelVersion: "1", filedAt: now),
            VectorPayloadInput(itemID: "shared-item", vectorIndex: 1,
                               payload: VectorPayload(engram: Engram(blocks: 1, 0, 0, 0)),
                               modelID: "test-model", modelVersion: "1", filedAt: now),
        ]
        try await store.addPayloads(batch)
        try await store.publishResidentIndex()

        // Query with the zero-vector; both slots must appear in the k=4 result.
        let hits = try await store.findNearest(
            probe: Engram(blocks: 0, 0, 0, 0), modelID: "test-model", limit: 4)

        #expect(hits.count == 2,
                "both same-itemID entries must survive after deferred publish; got \(hits.count)")
        // vec0 (distance 0) must rank first.
        #expect(hits[0].itemID == "shared-item")
        #expect(hits[0].distance == 0, "zero-distance slot must rank first")
        // vec1 (distance 1) must rank second.
        #expect(hits[1].itemID == "shared-item")
        #expect(hits[1].distance == 1, "one-bit-set slot must rank second")
    }

    @Test func deferredRevisionsPublishOnlyFinalModelVersion() async throws {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let store = VectorStore(storage: storage, sidecarURL: nil)
        let now = Date(timeIntervalSince1970: 1_700_000_000)

        try await store.beginDeferredIndex()
        try await store.addPayloads([
            VectorPayloadInput(
                itemID: "versioned", vectorIndex: 0,
                payload: VectorPayload(engram: Engram(blocks: 0, 0, 0, 0)),
                modelID: "test-model", modelVersion: "1", filedAt: now)
        ])
        try await store.addPayloads([
            VectorPayloadInput(
                itemID: "versioned", vectorIndex: 0,
                payload: VectorPayload(engram: Engram(blocks: 7, 0, 0, 0)),
                modelID: "test-model", modelVersion: "2", filedAt: now)
        ])
        try await store.publishResidentIndex()

        let hits = try await store.findNearest(
            probe: Engram(blocks: 7, 0, 0, 0),
            modelID: "test-model", limit: 10)
        #expect(hits.count == 1)
        #expect(hits.first?.itemID == "versioned")
        #expect(hits.first?.distance == 0)
    }

    // ── (f) Filed-at fidelity: millisecond precision survives the round trip ──

    /// SYNAPSEKIT_SPEC B-9 (filed-at fidelity): the caller's `filedAt` is
    /// persisted in the TEXT ISO8601 column and read back as `StoredVector.filedAt`
    /// at millisecond precision. The .123 sub-second part is the proof: a
    /// seconds-only write or read would come back as 1_700_000_000_000.
    @Test func filedAtRoundTripsAtMillisecondPrecisionThroughSQLite() async throws {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let store = VectorStore(storage: storage, sidecarURL: nil)

        let input = binaryInput(7, now: Date(timeIntervalSince1970: 1_700_000_000.123))
        try await store.addPayloads([input])

        let rows = try await store.vectors(forItemID: input.itemID)
        try #require(rows.count == 1, "expected one binary row for \(input.itemID); got \(rows.count)")
        // Double arithmetic on the epoch milliseconds: no Int narrowing of the instant.
        #expect((rows[0].filedAt.timeIntervalSince1970 * 1000).rounded() == 1_700_000_000_123)
    }
}
