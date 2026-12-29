import Foundation
import GeniusLocusKit
import PersistenceKit
import PersistenceKitSQLite
import SQLite3
import Testing
@testable import aria_mcp

struct CheckedSQLiteStorageRefusalTests: BinaryRunning, EstateFormatFixtures {
    /// A pre-ledger estate must be refused with upgrade guidance, without altering its files.
    @Test func binaryRefusesAPreLedgerEstateWithItsLineAndWritesNothing() throws {
        let binary = try #require(Self.binaryPath(), "The test build must provide its aria-mcp executable")
        let scratch = try Self.makeScratch()
        defer { try? FileManager.default.removeItem(at: scratch) }
        let estateDirectory = scratch.appendingPathComponent("pre-ledger-estate", isDirectory: true)
        try FileManager.default.createDirectory(at: estateDirectory, withIntermediateDirectories: false)
        let databaseURL = estateDirectory.appendingPathComponent("estate.sqlite")
        let fixture = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()
            .deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("packages/kits/PersistenceKit/Tests/Conformance/historical_reserve12.flat.sqlite")
        let original = try Data(contentsOf: fixture)
        try FileManager.default.copyItem(at: fixture, to: databaseURL)
        let before = try Self.snapshot(in: estateDirectory)
        #expect(before.main == original, "scratch copy must equal the historical fixture")

        let run = try Self.runBinary(binary, arguments: ["--db", estateDirectory.path], scratch: scratch, timeout: 10)

        #expect(run.completed, "aria-mcp exceeded ten seconds: \(run.stderr)")
        #expect(run.reason == .exit)
        #expect(run.status == 1, "stderr: \(run.stderr)")
        let line = "aria-mcp: cannot open SQLite estate at \"\(databaseURL.path)\": the estate predates the PersistenceKit schema ledger; run mootx01 upgrade with the estate stopped"
        #expect(run.stderr.split(separator: "\n", omittingEmptySubsequences: false).contains(Substring(line)),
                "stderr must contain the exact refusal line; got: \(run.stderr)")
        #expect(!run.stderr.contains("it is not an estate"), "stderr: \(run.stderr)")
        let after = try Self.snapshot(in: estateDirectory)
        #expect(after == before, "\(Self.changeMessage(before: before, after: after))")
    }

    @Test(arguments: [
        (name: "rollback", journalMode: "DELETE", header: UInt8(1)),
        (name: "wal", journalMode: "WAL", header: UInt8(2)),
    ])
    func refusedNonEstateKeepsBytes(name: String, journalMode: String, header: UInt8) async throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let databaseURL = directory.appendingPathComponent("ordinary.sqlite")
        let walURL = URL(fileURLWithPath: databaseURL.path + "-wal")

        var handle: OpaquePointer?
        defer { if let handle { sqlite3_close(handle) } }
        try #require(try SQLiteOpen.sqliteOpenV2(databaseURL.path, &handle, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil) == SQLITE_OK)
        try #require(sqlite3_exec(handle, "PRAGMA journal_mode=\(journalMode);", nil, nil, nil) == SQLITE_OK)
        try #require(sqlite3_exec(handle, "CREATE TABLE example (value TEXT); INSERT INTO example VALUES ('row');", nil, nil, nil) == SQLITE_OK)
        // Preserve the committed WAL before SQLite checkpoints it on last close.
        let copies: (Data, Data)? = journalMode == "WAL"
            ? (try Data(contentsOf: databaseURL), try Data(contentsOf: walURL)) : nil
        try #require(sqlite3_close(handle) == SQLITE_OK)
        handle = nil
        if let copies {
            try copies.0.write(to: databaseURL)
            try copies.1.write(to: walURL)
        }

        let before = try Data(contentsOf: databaseURL)
        try #require(before.count >= 20)
        #expect(Array(before[18...19]) == [header, header], "\(name) fixture header")
        let walBefore = FileManager.default.fileExists(atPath: walURL.path) ? try Data(contentsOf: walURL) : Data()
        if journalMode == "WAL" {
            try #require(walBefore.count > 0, "wal fixture must retain committed frames")
        }

        await #expect(throws: AriaMCPMain.CreationRefusal.notAnEstate, "\(name) WAL before: \(walBefore.count) bytes") {
            let opened = try await AriaMCPMain.checkedSQLiteStorage(databaseURL: databaseURL, encryption: .plaintext, frozen: false)
            await opened.storage.close()
        }

        let after = try Data(contentsOf: databaseURL)
        let walAfter = FileManager.default.fileExists(atPath: walURL.path) ? try Data(contentsOf: walURL) : Data()
        #expect(before == after && walBefore == walAfter,
                "\(name): main bytes \(before.count) -> \(after.count), header 18-19 \(Array(before.dropFirst(18).prefix(2))) -> \(Array(after.dropFirst(18).prefix(2))); WAL bytes \(walBefore.count) -> \(walAfter.count)")
    }
}
