import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SQLite3
import Testing
import CorpusKitTestSupport
@testable import CorpusKit

extension BM25OverlayIntegrationTests {
    enum Rollback: Error { case requested }

    func estate() async throws -> (SQLiteStorage, InvertedIndexStore, URL) {
        let url = TestScratch.directory.appendingPathComponent("overlay-\(UUID().uuidString).sqlite3")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5)))
        let store = try await InvertedIndexStore.openForStorage(storage: storage)
        for (id, tokens) in [("a", ["oldonly", "common"]), ("b", ["common", "blue"]),
                             ("c", ["common"]), ("d", ["blue"]),
                             ("e", ["green"]), ("f", ["common", "green"])] {
            try await store.index(itemID: id, tokens: tokens)
        }
        _ = try await store.topK(queryTerms: ["common"], k: 10)
        return (storage, store, url)
    }

    func hideTables(_ url: URL) throws {
        var db: OpaquePointer?
        let status = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READWRITE, nil)
        defer { sqlite3_close(db) }
        try #require(status == SQLITE_OK)
        sqlite3_busy_timeout(db, 5_000)
        try #require(sqlite3_exec(db, "ALTER TABLE iix_termfreqs RENAME TO hidden_termfreqs; ALTER TABLE iix_doclens RENAME TO hidden_doclens", nil, nil, nil) == SQLITE_OK)
    }

    func joined(_ store: InvertedIndexStore, _ storage: SQLiteStorage, id: String, tokens: [String]) async throws {
        await store.beginWrites()
        let change = try await storage.transaction(isolation: .serializable) { txn in
            try await store.index(itemID: id, tokens: tokens, into: txn.rowStore)
        }
        await store.commitWrites([change])
    }
}
