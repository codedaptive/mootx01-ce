// Joins the GLK classifier with real PersistenceKit SQLite storage (S-513).
// A non-empty SQLite file with no tables is not a new database. The CLI schema
// step's existing twins cover upgrade refusal; this proof covers classify(storage:).
// Rust twin: tests/integration/tableless_sqlite_classification_tests.rs.

import Foundation
import Testing
import GeniusLocusKit
import PersistenceKit
import PersistenceKitSQLite
import SQLite3

@Suite("GLK classification joins PersistenceKit SQLite without creating an estate")
struct TablelessSQLiteClassificationTests {
    private struct FixtureFailure: Error {
        let operation: String
        let code: Int32
    }

    /// Write only a database header; opening an SQLite handle alone can leave zero bytes.
    private static func writeHeader(at url: URL) throws {
        var database: OpaquePointer?
        let opened = try SQLiteOpen.sqliteOpenV2(
            url.path, &database, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil)
        guard opened == SQLITE_OK, let database else {
            sqlite3_close(database)
            throw FixtureFailure(operation: "open header-only fixture", code: opened)
        }
        let written = sqlite3_exec(database, "PRAGMA user_version = 7", nil, nil, nil)
        let closed = sqlite3_close(database)
        guard written == SQLITE_OK else {
            throw FixtureFailure(operation: "write header-only fixture", code: written)
        }
        guard closed == SQLITE_OK else {
            throw FixtureFailure(operation: "close header-only fixture", code: closed)
        }
    }

    @Test("a non-empty tableless SQLite file is refused as notAnEstate and gains no table or ledger")
    func nonEmptyTablelessSQLiteIsNotAnEstate() async throws {
        let root = FileManager.default.temporaryDirectory
            .appendingPathComponent("glk-tableless-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: false)
        defer {
            do { try FileManager.default.removeItem(at: root) }
            catch { Issue.record("could not remove tableless SQLite fixture: \(error)") }
        }
        let url = root.appendingPathComponent("estate.sqlite")
        try Self.writeHeader(at: url)
        let size = try FileManager.default.attributesOfItem(atPath: url.path)[.size] as? NSNumber
        try #require((size?.uint64Value ?? 0) > 0, "the fixture must not be a zero-byte new database")
        #expect(try EstateDatabaseClassifier.sqliteFile(at: url) == nil,
                "the pre-open path classifier must not mint a new-database token")

        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
        do {
            try #require(try await storage.hasNoTables(), "the fixture must have no tables")
            #expect(try await storage.schemaLedgerVersion(for: "GLKEstateFormat") == .absent)

            #expect(try await EstateDatabaseClassifier.classify(storage: storage) == .notAnEstate,
                    "an opened non-empty SQLite file never becomes new merely because it has no tables")
            #expect(try await EstateDatabaseClassifier.classifyExistingSQLite(storage: storage) == .notAnEstate)

            #expect(try await storage.hasNoTables(), "classification must create no table")
            #expect(try await storage.schemaLedgerVersion(for: "GLKEstateFormat") == .absent,
                    "classification must create no ledger")
            #expect(try await EstateFormatStore(storage: storage).readIfPresent() == nil,
                    "classification must create no estate-format stamp")
            await storage.close()
        } catch {
            await storage.close()
            throw error
        }
    }
}
