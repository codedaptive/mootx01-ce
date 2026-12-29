#if os(macOS)
import Foundation
import GeniusLocusKit
import LocusKit
import Mootx01TestSupport
import PersistenceKit
import PersistenceKitSQLite
import SQLite3
import Testing

extension UpgradeChainStepsTests {
    static func historicalStamp(_ url: URL, future: Bool = false) throws {
        var db: OpaquePointer?
        let rc = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READWRITE, nil)
        defer { sqlite3_close(db) }
        try #require(rc == SQLITE_OK)
        let sql = future
            ? "UPDATE glk_estate_format SET major = 9, minor = 9 WHERE id = 'estate-format'"
            : "UPDATE glk_estate_format SET major = 1, minor = 18 WHERE id = 'estate-format'"
        try #require(sqlite3_exec(db, sql, nil, nil, nil) == SQLITE_OK)
        try #require(sqlite3_changes(db) == 1)
    }

    static func provisionReserve12(_ url: URL) async throws {
        let fixture = url.appendingPathExtension("reserve-fixture")
        try FileManager.default.moveItem(at: url, to: fixture)
        let newDatabase = try #require(try EstateDatabaseClassifier.sqliteFile(at: url))
        try FileManager.default.moveItem(at: fixture, to: url)
        do {
            var db: OpaquePointer?
            let rc = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READWRITE, nil)
            defer { sqlite3_close(db) }
            try #require(rc == SQLITE_OK)
            try #require(sqlite3_exec(db, "DROP TABLE _storagekit_audit", nil, nil, nil) == SQLITE_OK)
        }
        let storage = try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(),
            backend: .sqlite(url: url, busyTimeout: 5.0)))
        do {
            let kit = GeniusLocusKit()
            let handle = try await kit.provision(
                newDatabase: newDatabase, storage: storage,
                owner: OwnerCredentials(ownerIdentifier: "upgrade-schema-step-order"),
                params: EstateProvisionParams(estateName: "upgrade-schema-step-order", kind: .glk,
                    zoomWindowLow: 1, zoomWindowHigh: 10, frameworkProfile: "KnowledgeWork",
                    syncMode: .none, lifetime: .ephemeral),
                embeddingModels: [.deterministic], now: testNow)
            try await kit.close(handle)
            await storage.close()
        } catch {
            await storage.close()
            throw error
        }
    }

    static func storedFormat(_ url: URL) throws -> (Int32, Int32) {
        var db: OpaquePointer?
        let rc = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READONLY, nil)
        defer { sqlite3_close(db) }
        try #require(rc == SQLITE_OK)
        var statement: OpaquePointer?
        defer { sqlite3_finalize(statement) }
        try #require(sqlite3_prepare_v2(db, "SELECT major, minor FROM glk_estate_format WHERE id = 'estate-format'", -1, &statement, nil) == SQLITE_OK)
        try #require(sqlite3_step(statement) == SQLITE_ROW)
        return (sqlite3_column_int(statement, 0), sqlite3_column_int(statement, 1))
    }
}
#endif
