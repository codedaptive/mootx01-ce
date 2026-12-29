import Foundation
import GeniusLocusKit
import PersistenceKit
import PersistenceKitSQLite
import SQLite3
import Testing
@testable import aria_mcp

struct FrozenRecallReadTests: EstateFormatFixtures {
    @Test func frozenOpenServesAReadTransactionAndKeepsTheRollbackJournal() async throws {
        let directory = try Self.makeDirectory()
        defer { try? FileManager.default.removeItem(at: directory) }
        let url = try await Self.makeEstate(in: directory, stamp: EstateFormatVersion.current)

        try Self.executeKeepingWAL("PRAGMA journal_mode=DELETE;", at: url)

        let fixture = try Data(contentsOf: url)
        try #require(fixture.count >= 20)
        try #require(Array(fixture[18...19]) == [1, 1])
        try #require(!FileManager.default.fileExists(atPath: url.path + "-wal"))
        try #require(!FileManager.default.fileExists(atPath: url.path + "-journal"))
        let before = try Data(contentsOf: url)

        let checked = try await AriaMCPMain.checkedSQLiteStorage(
            databaseURL: url, encryption: .plaintext, frozen: true)
        #expect(checked.newDatabase == nil)
        let count: Int
        do {
            count = try await checked.storage.transaction(isolation: .serializable) {
                try await $0.rowStore.count(table: "glk_estate_format", where: nil)
            }
        } catch {
            await checked.storage.close()
            throw error
        }
        await checked.storage.close()
        #expect(count == 1)

        let after = try Data(contentsOf: url)
        #expect(after == before)
        try #require(after.count >= 20)
        #expect(Array(after[18...19]) == [1, 1])

        var handle: OpaquePointer?
        defer { if let handle { sqlite3_close(handle) } }
        try #require(try SQLiteOpen.sqliteOpenV2(url.path, &handle, SQLITE_OPEN_READONLY, nil) == SQLITE_OK)
        var statement: OpaquePointer?
        defer { if let statement { sqlite3_finalize(statement) } }
        try #require(sqlite3_prepare_v2(handle, "PRAGMA journal_mode;", -1, &statement, nil) == SQLITE_OK)
        try #require(sqlite3_step(statement) == SQLITE_ROW)
        let mode = try #require(sqlite3_column_text(statement, 0))
        #expect(String(cString: mode) == "delete")
    }
}
