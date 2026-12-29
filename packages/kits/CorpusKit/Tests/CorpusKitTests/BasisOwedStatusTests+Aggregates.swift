// BasisOwedStatusTests: aggregates tests. The suite and its traits are declared in BasisOwedStatusTests.swift.

import Testing
import Foundation
import PersistenceKit
import CorpusKitProviders
@testable import CorpusKit
import CorpusKitTestSupport

extension BasisOwedStatusTests {
    @Test("trainedChunkCount reads only metadata and matches load")
    func trainedChunkCountMatchesLoad() async throws {
        let (storage, counters) = try await makeCounted()
        defer { Task { await storage.close() } }
        try await storage.migrate(to: BasisStore.schemaDeclaration)
        let store = BasisStore(storage: storage, chunkByteLimit: 16)
        #expect(try await store.trainedChunkCount(modelID: "m", modelVersion: "1") == nil, "no row")

        try await store.upsert(PersistedBasis(
            modelID: "m", modelVersion: "1", basis: Data((0..<100).map { UInt8($0) }), // 7 parts
            trainedAt: Date(timeIntervalSince1970: 1_750_000_000), trainedChunkCount: 42))
        counters.reset()
        #expect(try await store.trainedChunkCount(modelID: "m", modelVersion: "1") == 42)
        #expect(counters.basisPayloadRows == 0)
        #expect(try await store.load(modelID: "m", modelVersion: "1")?.trainedChunkCount == 42)
        #expect(try await store.trainedChunkCount(modelID: "m", modelVersion: "other") == nil)
    }

    @Test("activeIndexedCount is one aggregate equal to the active-states count")
    func activeIndexedCountIsAggregate() async throws {
        let (storage, counters) = try await makeCounted()
        let source = MapSource()
        await seed(source, 4)
        let engine = try await makeEngine(storage, source, models: [.deterministic])
        defer { Task { await storage.close() } }
        try await engine.reindex(now: Date(timeIntervalSince1970: 1_700_000_000))
        // Four records reindexed, none removed: the aggregate must equal the number of
        // rows activeIndexedStates lists, and read no index-state row to get it.
        let store = CorpusIndexStateStore(storage: storage)
        let expected = try await store.activeIndexedStates().count
        #expect(expected == 4)
        counters.reset()
        #expect(try await store.activeIndexedCount() == expected)
        #expect(counters.indexStateRows == 0)
    }

    @Test("engine count() equals the listed active count and reads no state row")
    func engineCountIsAggregate() async throws {
        let (storage, counters) = try await makeCounted()
        let source = MapSource()
        await seed(source, 4)
        let engine = try await makeEngine(storage, source, models: [.deterministic])
        defer { Task { await storage.close() } }
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        try await engine.reindex(now: now)
        // A tombstone and a feed-cursor sentinel row: neither is an active indexed row.
        let store = CorpusIndexStateStore(storage: storage)
        let ids = try await engine.indexedContentIDs()
        try await store.softRemove(contentID: ids[0], now: now)
        try await store.advance(CorpusIndexState(
            contentID: CorpusContentEngine.feedCursorRowID, revision: 0, digest: "",
            indexVersion: 0, appliedCursor: "c1", updatedAt: now, operationalBitmap: 0))
        let listed = try await engine.indexedContentIDs().count
        #expect(listed == 3)
        counters.reset()
        #expect(try await engine.count() == listed)
        #expect(counters.indexStateRows == 0)
    }
}
