import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SQLite3
import Testing

@testable import CorpusKit
import CorpusKitTestSupport

private let bm25ErrorNow = Date(timeIntervalSince1970: 1_700_000_000)

private struct BM25RawSQLiteError: Error, CustomStringConvertible {
    let description: String
}

private func renameBM25Table(_ url: URL, from: String, to: String) throws {
    var db: OpaquePointer?
    let rc = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READWRITE, nil)
    defer { sqlite3_close(db) }
    guard rc == SQLITE_OK, let db else {
        throw BM25RawSQLiteError(description: "sqlite open failed: \(rc)")
    }
    sqlite3_busy_timeout(db, 5_000)
    guard sqlite3_exec(db, "ALTER TABLE \(from) RENAME TO \(to)", nil, nil, nil) == SQLITE_OK else {
        throw BM25RawSQLiteError(description: String(cString: sqlite3_errmsg(db)))
    }
}

private func bm25ScratchStorage() throws -> (SQLiteStorage, URL) {
    let url = TestScratch.directory.appendingPathComponent("bm25-\(UUID().uuidString).sqlite")
    let storage = try SQLiteStorage(configuration: EstateConfiguration(
        estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0),
        residencyHint: .ramResident))
    return (storage, url)
}

private func bm25EngineFixture() async throws -> (CorpusContentEngine, URL) {
    let (storage, url) = try bm25ScratchStorage()
    try await migrateStandaloneProfile(storage)
    let documents = CorpusDocumentStore(storage: storage)
    let engine = try await CorpusContentEngine(
        storage: storage,
        configuration: CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent),
        source: documents, models: [.deterministic])
    try await documents.put("harbour lantern", id: "doc-1", now: bm25ErrorNow)
    try await engine.indexContent(id: "doc-1", now: bm25ErrorNow)
    let rows = try await storage.rowStore.query(table: "iix_termfreqs", where: nil)
    try #require(!rows.isEmpty)
    return (engine, url)
}

private func bm25StoreFixture() async throws -> (InvertedIndexStore, URL) {
    let (storage, url) = try bm25ScratchStorage()
    try await storage.migrate(to: InvertedIndexStore.schemaDeclaration)
    let store = try await InvertedIndexStore.openForStorage(storage: storage)
    try await store.open()
    try await store.index(itemID: "doc-1", tokens: ["harbour", "lantern"])
    let rows = try await storage.rowStore.query(table: "iix_termfreqs", where: nil)
    try #require(!rows.isEmpty)
    return (store, url)
}

@Suite(.scratchDirectory)
struct BM25ReadErrorTests {
    @Test func bm25TopKSurfacesAFailedKeywordLoad() async throws {
        let (engine, url) = try await bm25EngineFixture()
        try renameBM25Table(url, from: "iix_termfreqs", to: "hidden_termfreqs")
        await #expect(throws: (any Error).self) {
            _ = try await engine.bm25TopK(query: "harbour", limit: 10)
        }
        await #expect(throws: (any Error).self) {
            _ = try await engine.bm25TopK(query: "harbour", limit: 10, within: ["doc-1"])
        }
    }

    @Test func recallSurfacesAFailedKeywordLoad() async throws {
        let (engine, url) = try await bm25EngineFixture()
        try renameBM25Table(url, from: "iix_termfreqs", to: "hidden_termfreqs")
        await #expect(throws: (any Error).self) {
            _ = try await engine.recall("harbour", limit: 10, now: bm25ErrorNow)
        }
    }

    @Test func bm25TopKBySourceSurfacesAFailedKeywordLoad() async throws {
        let (engine, url) = try await bm25EngineFixture()
        try renameBM25Table(url, from: "iix_termfreqs", to: "hidden_termfreqs")
        await #expect(throws: (any Error).self) {
            _ = try await engine.bm25TopKBySource(query: "harbour", limit: 10)
        }
        await #expect(throws: (any Error).self) {
            _ = try await engine.bm25TopKBySource(query: "harbour", limit: 10, within: ["doc-1"])
        }
    }

    @Test func storeTopKSurfacesAFailedLoad() async throws {
        let (store, url) = try await bm25StoreFixture()
        try renameBM25Table(url, from: "iix_termfreqs", to: "hidden_termfreqs")
        await #expect(throws: (any Error).self) {
            _ = try await store.topK(queryTerms: ["harbour"], k: 10)
        }
        await #expect(throws: (any Error).self) {
            _ = try await store.topK(queryTerms: ["harbour"], k: 10, isAllowed: { $0 == "doc-1" })
        }
    }

    @Test func storeBuildIndexSurfacesAFailedLoad() async throws {
        let (store, url) = try await bm25StoreFixture()
        try renameBM25Table(url, from: "iix_doclens", to: "hidden_doclens")
        await #expect(throws: (any Error).self) {
            _ = try await store.buildIndex()
        }
    }

    @Test func storeDocumentCountSurfacesAFailedRead() async throws {
        let (store, url) = try await bm25StoreFixture()
        try renameBM25Table(url, from: "iix_doclens", to: "hidden_doclens")
        await #expect(throws: (any Error).self) {
            _ = try await store.documentCount()
        }
    }

    @Test func aFailedKeywordLoadIsNotCachedAsAnEmptyIndex() async throws {
        let (store, url) = try await bm25StoreFixture()
        try renameBM25Table(url, from: "iix_termfreqs", to: "hidden_termfreqs")
        await #expect(throws: (any Error).self) {
            _ = try await store.topK(queryTerms: ["harbour"], k: 10)
        }
        try renameBM25Table(url, from: "hidden_termfreqs", to: "iix_termfreqs")
        let hits = try await store.topK(queryTerms: ["harbour"], k: 10)
        #expect(hits.map(\.itemID) == ["doc-1"])
    }
}
