import Foundation
import GeniusLocusKit
import PersistenceKit
import PersistenceKitSQLite
import SQLite3
import Testing

struct HalfMigratedEstateRefusalTests: BinaryRunning, EstateFormatFixtures {
    @Test func binaryRefusesAHalfMigratedEstateWithItsLineAndWritesNothing() async throws {
        let binary = try #require(Self.binaryPath(), "The test build must provide its aria-mcp executable")
        let scratch = try Self.makeScratch()
        defer { try? FileManager.default.removeItem(at: scratch) }
        let estateDirectory = scratch.appendingPathComponent("half-migrated-estate", isDirectory: true)
        try FileManager.default.createDirectory(at: estateDirectory, withIntermediateDirectories: false)
        let databaseURL = estateDirectory.appendingPathComponent("estate.sqlite")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: databaseURL, busyTimeout: 5),
            encryptionConfig: .plaintext, cacheConfig: .disabled))
        try await storage.migrate(to: SchemaDeclaration(kitID: "HalfMigratedFixture", version: 1, tables: []))
        await storage.close()

        var db: OpaquePointer?
        try #require(try SQLiteOpen.sqliteOpenV2(databaseURL.path, &db, SQLITE_OPEN_READONLY, nil) == SQLITE_OK)
        do {
            defer { sqlite3_close(db) }
            var tables: OpaquePointer?
            try #require(sqlite3_prepare_v2(db, "SELECT name FROM sqlite_master WHERE type = 'table'", -1, &tables, nil) == SQLITE_OK)
            var names: Set<String> = []
            while sqlite3_step(tables) == SQLITE_ROW {
                names.insert(String(cString: sqlite3_column_text(tables, 0)))
            }
            sqlite3_finalize(tables)
            try #require(names.contains("_storagekit_migrations"))
            try #require(names.contains("_storagekit_audit"))
            try #require(!names.contains("glk_estate_format"))
            var ledger: OpaquePointer?
            try #require(sqlite3_prepare_v2(
                db, "SELECT count(*) FROM _storagekit_migrations WHERE kit_id != '\(StorageLayoutLedger.kitID)'",
                -1, &ledger, nil) == SQLITE_OK)
            defer { sqlite3_finalize(ledger) }
            try #require(sqlite3_step(ledger) == SQLITE_ROW)
            try #require(sqlite3_column_int(ledger, 0) == 1)
        }

        let before = try Self.snapshot(in: estateDirectory)
        let run = try Self.runBinary(binary, arguments: ["--db", estateDirectory.path], scratch: scratch, timeout: 10)
        #expect(run.completed, "aria-mcp exceeded ten seconds: \(run.stderr)")
        #expect(run.reason == .exit, "stderr: \(run.stderr)")
        #expect(run.status == 1, "stderr: \(run.stderr)")
        let line = "aria-mcp: cannot open SQLite estate at \"\(databaseURL.path)\": estate is initialized but carries no format stamp; run mootx01 upgrade with the estate stopped"
        #expect(run.stderr.split(separator: "\n", omittingEmptySubsequences: false).contains(Substring(line)),
                "stderr must contain the exact refusal line; got: \(run.stderr)")
        #expect(!run.stderr.contains("ARIA_MCP fatal:"), "stderr: \(run.stderr)")
        let after = try Self.snapshot(in: estateDirectory)
        #expect(after == before, "\(Self.changeMessage(before: before, after: after))")
    }
}
