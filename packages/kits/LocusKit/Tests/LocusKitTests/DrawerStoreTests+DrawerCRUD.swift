import Foundation
import PersistenceKit
import SubstrateTypes
import Testing
@testable import LocusKit

extension DrawerStoreTests {
    // MARK: - Drawer CRUD

    @Test("addDrawer + getDrawer round-trip")
    func addGetDrawer() async throws {
        let (store, url) = try await makeStore()
        let d = sampleDrawer()
        try await store.addDrawer(d, now: TestInstant.now)
        let loaded = try await store.getDrawer(id: d.id)
        #expect(loaded == d)
    }

    @Test("getDrawer returns nil for unknown id")
    func getDrawerMiss() async throws {
        let (store, url) = try await makeStore()
        #expect(try await store.getDrawer(id: "99999999-9999-4999-8999-999999999999") == nil)
    }

    @Test("getDrawers(ids:) returns the requested drawers, equivalent to getDrawer")
    func getDrawersBatchEquivalence() async throws {
        let (store, url) = try await makeStore()
        let a = sampleDrawer(id: "a")
        let b = sampleDrawer(id: "b")
        let c = sampleDrawer(id: "c")
        try await store.addDrawer(a, now: TestInstant.now)
        try await store.addDrawer(b, now: TestInstant.now)
        try await store.addDrawer(c, now: TestInstant.now)
        // Batch-load a subset; each row must be byte-for-byte the single-load row.
        let batch = try await store.getDrawers(ids: [a.id, c.id])
        let byID = Dictionary(uniqueKeysWithValues: batch.map { ($0.id, $0) })
        #expect(byID.count == 2)
        #expect(byID[a.id] == (try await store.getDrawer(id: a.id)))
        #expect(byID[c.id] == (try await store.getDrawer(id: c.id)))
        #expect(byID[b.id] == nil)
    }

    @Test("getDrawers(ids:) returns [] for empty input without touching storage")
    func getDrawersEmpty() async throws {
        let (store, url) = try await makeStore()
        #expect(try await store.getDrawers(ids: []) == [])
    }

    @Test("strict active maintenance page fails instead of skipping a corrupt row")
    func strictActivePageRejectsCorruptDrawer() async throws {
        let url = makeTempURL()
        let storage = TestStorage.sqlite(url)
        let store = try await DrawerStore(storage: storage, now: TestInstant.now)
        let corrupt = sampleDrawer(id: "00000000-0000-4000-8000-000000000001")
        let later = sampleDrawer(id: "00000000-0000-4000-8000-000000000002")
        try await store.addDrawer(corrupt, now: TestInstant.now)
        try await store.addDrawer(later, now: TestInstant.now)
        _ = try await storage.rowStore.update(
            table: "drawers",
            values: ["lineageID": .text("not-a-uuid")],
            where: .eq(Column(table: "drawers", name: "id"), .text(corrupt.id)))

        let resilient = try await store.activeDrawersAfter(id: nil, limit: 200)
        #expect(resilient.map(\.id) == [later.id])
        await #expect(throws: (any Error).self) {
            _ = try await store.activeDrawersAfterStrict(id: nil, limit: 200)
        }
    }

    @Test("getDrawers(ids:) omits unknown ids and de-duplicates repeats")
    func getDrawersMissesAndDupes() async throws {
        let (store, url) = try await makeStore()
        let a = sampleDrawer(id: "a")
        try await store.addDrawer(a, now: TestInstant.now)
        let unknown = TestStorage.tid("zz")
        // Repeat a.id and include an unknown id: result is exactly one row.
        let batch = try await store.getDrawers(ids: [a.id, a.id, unknown])
        #expect(batch.count == 1)
        #expect(batch.first == a)
    }

    @Test("getDrawers(ids:) chunks past the SQLite bind-parameter ceiling")
    func getDrawersChunkingBeyond900() async throws {
        let (store, url) = try await makeStore()
        // DrawerStore.getDrawers uses chunkSize = 900; 901 present ids
        // cross it, matching the Rust get_drawers_at chunk fixture.
        let count = 901
        // Keep the capture path, but seed this read fixture in one transaction.
        // Distinct ids per row; sampleDrawer derives content from the id.
        let drawers = (0..<count).map { sampleDrawer(id: "row-\($0)") }
        try await store.insertCaptureBatch(drawers, now: t(1_700_000_000))
        let ids = drawers.map(\.id)
        let batch = try await store.getDrawers(ids: ids)
        #expect(batch.count == count)
        #expect(Set(batch.map(\.id)) == Set(ids))
    }

    @Test("addDrawer rejects duplicate id with duplicateKey")
    func addDrawerDuplicateRejected() async throws {
        let (store, url) = try await makeStore()
        try await store.addDrawer(sampleDrawer(), now: TestInstant.now)
        // The storage layer surfaces a PRIMARY KEY collision as
        // StorageError.duplicateKey rather than a raw SQLite string.
        await #expect(throws: StorageError.self) {
            try await store.addDrawer(sampleDrawer(), now: TestInstant.now)
        }
    }

    @Test("addDrawer rejects empty parentNodeId with invalidContent")
    func emptyParentNodeIdRejected() async throws {
        let (store, url) = try await makeStore()
        let d = Drawer(id: TestStorage.tid("d"), content: "c", parentNodeId: "",
                       addedBy: "b", filedAt: t(1), embeddingModelID: "m")
        do {
            try await store.addDrawer(d, now: TestInstant.now)
            Issue.record("expected invalidContent for empty parentNodeId")
        } catch let LocusKitError.invalidContent(message) {
            #expect(message == "parentNodeId must not be empty")
        }
    }

    @Test("addDrawer rejects empty content with invalidContent")
    func emptyContentRejected() async throws {
        let (store, url) = try await makeStore()
        let d = Drawer(id: TestStorage.tid("d"), content: "", parentNodeId: "test-parent",
                       addedBy: "b", filedAt: t(1), embeddingModelID: "m")
        do {
            try await store.addDrawer(d, now: TestInstant.now)
            Issue.record("expected invalidContent for empty content")
        } catch let LocusKitError.invalidContent(message) {
            #expect(message == "content must not be empty")
        }
    }
}
