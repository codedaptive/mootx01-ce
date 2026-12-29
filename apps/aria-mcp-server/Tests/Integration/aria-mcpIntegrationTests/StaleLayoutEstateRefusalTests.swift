import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SQLite3
import Testing

struct StaleLayoutEstateRefusalTests: BinaryRunning, EstateFormatFixtures {
    @Test func binaryRefusesAStaleLayoutEstateWithItsCauseAndWritesNothing() async throws {
        let binary = try #require(Self.binaryPath(), "The test build must provide its aria-mcp executable")
        let scratch = try Self.makeScratch()
        defer { try? FileManager.default.removeItem(at: scratch) }
        let estateDirectory = scratch.appendingPathComponent("layout-estate", isDirectory: true)
        try FileManager.default.createDirectory(at: estateDirectory, withIntermediateDirectories: false)
        _ = try await Self.makeEstate(in: estateDirectory, stamp: .current)
        let databaseURL = estateDirectory.appendingPathComponent("estate.sqlite")

        var db: OpaquePointer?
        try #require(try SQLiteOpen.sqliteOpenV2(
            databaseURL.path, &db, SQLITE_OPEN_READWRITE | SQLITE_OPEN_FULLMUTEX, nil) == SQLITE_OK)
        do {
            let connection = try #require(db)
            defer { sqlite3_close_v2(connection) }
            try #require(sqlite3_exec(
                connection, "DELETE FROM _storagekit_migrations WHERE kit_id = '\(StorageLayoutLedger.kitID)'",
                nil, nil, nil) == SQLITE_OK)
            try #require(sqlite3_changes(connection) == 1)
        }

        let before = try Self.snapshot(in: estateDirectory)
        let run = try Self.runBinary(binary, arguments: ["--db", estateDirectory.path], scratch: scratch, timeout: 10)
        #expect(run.completed, "aria-mcp exceeded ten seconds: \(run.stderr)")
        #expect(run.reason == .exit, "stderr: \(run.stderr)")
        #expect(run.status == 1, "stderr: \(run.stderr)")
        let line = "aria-mcp: cannot open SQLite estate at \"\(databaseURL.path)\": estate storage layout requires migration: persistence-kit-layout at 0, current 1; run mootx01 upgrade with the estate stopped"
        #expect(run.stderr.split(separator: "\n", omittingEmptySubsequences: false).contains(Substring(line)),
                "stderr must contain the exact refusal line; got: \(run.stderr)")
        #expect(!run.stderr.contains("ARIA_MCP fatal:"), "stderr: \(run.stderr)")
        let after = try Self.snapshot(in: estateDirectory)
        #expect(after == before, "\(Self.changeMessage(before: before, after: after))")
    }
}
