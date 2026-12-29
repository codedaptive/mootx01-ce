// UpgradeMatrixRecordsCompositeLedgerTests.swift
//
// The upgrade's matrix-records step leaves the GeniusLocusKit composite ledger
// at the live composite version (S-498 item 2).

#if os(macOS)
import Foundation
import Testing
import GeniusLocusKit
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitSchemaMigrations
// The C declarations only; the database is opened through `SQLiteOpen`.
import SQLite3
@testable import mootx01

/// Pins that `UpgradeCommand.matrixRecordsUpgrade` writes the GeniusLocusKit
/// composite ledger row at `GeniusLocusKitSchema.version`, so the run that
/// migrates LocusKit brings the composite current before any later step. The
/// Rust port's matrix-records step does the same through its maintenance open,
/// which wires GLK (`packages/kits/AriaMcpKit/rust/src/estate_registry.rs:1800`).
/// Integration kind: it opens a real SQLite file under a temporary directory.
@Suite("Upgrade matrix-records step: GeniusLocusKit composite ledger", .quietOutput)
struct UpgradeMatrixRecordsCompositeLedgerTests {

    struct RawSQLFailure: Error, CustomStringConvertible {
        let description: String
    }

    /// The composite version the estate file's ledger records, read through a
    /// storage of its own that is closed before returning. 0 when no row exists.
    private static func storedCompositeVersion(at url: URL) async throws -> Int {
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
        do {
            let version = try await storage.currentSchemaVersion(for: GeniusLocusKitSchema.kitID)
            await storage.close()
            return version
        } catch {
            await storage.close()
            throw error
        }
    }

    /// Runs one write statement on a raw read-write handle and returns the
    /// number of rows it changed. Raw access is needed because the schema ledger
    /// `_storagekit_migrations` is reserved to PersistenceKit and has no row API.
    private static func rawExecute(_ url: URL, _ sql: String) throws -> Int32 {
        var db: OpaquePointer?
        let rc = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READWRITE, nil)
        // sqlite3_close accepts nil, so the handle is closed even when the open failed.
        defer { sqlite3_close(db) }
        guard rc == SQLITE_OK, let handle = db else {
            throw RawSQLFailure(description: "sqlite3_open_v2 returned \(rc)")
        }
        guard sqlite3_exec(handle, sql, nil, nil, nil) == SQLITE_OK else {
            throw RawSQLFailure(description: String(cString: sqlite3_errmsg(handle)))
        }
        return sqlite3_changes(handle)
    }

    @Test("a current-format estate whose composite ledger is one behind leaves the matrix-records step at the live GeniusLocusKitSchema.version")
    func matrixRecordsStepStampsTheCompositeLedger() async throws {
        let dir = FileManager.default.temporaryDirectory
            .appendingPathComponent("upgrade-matrix-composite-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let url = dir.appendingPathComponent("estate.db")
        let configuration = EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0))
        let now = Date(timeIntervalSince1970: 1_800_000_000)

        _ = try await UpgradeCommand.matrixRecordsUpgrade(configuration: configuration,
            identityKeyStore: nil, admission: mintSchemaUpgradeAdmission(), now: now)
        let lowered = try Self.rawExecute(url,
            "UPDATE _storagekit_migrations SET version = version - 1 WHERE kit_id = '\(GeniusLocusKitSchema.kitID)'")
        try #require(lowered == 1, "the fixture must hold one composite ledger row to lower")
        let before = try await Self.storedCompositeVersion(at: url)
        try #require(before == GeniusLocusKitSchema.version - 1,
                     "the fixture's composite ledger must sit one below the live version; it holds \(before)")

        _ = try await UpgradeCommand.matrixRecordsUpgrade(configuration: configuration,
            identityKeyStore: nil, admission: mintSchemaUpgradeAdmission(), now: now)

        let after = try await Self.storedCompositeVersion(at: url)
        #expect(after == GeniusLocusKitSchema.version,
                "the composite ledger after the matrix-records step is \(after), not the live \(GeniusLocusKitSchema.version)")
    }
}
#endif
