#if os(macOS)
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import SQLite3
import Testing
import VaultKit

extension UpgradePalaceReimportAfterBackfillTests {
    static let now = Date(timeIntervalSince1970: 1_790_000_000)

    static func execute(_ url: URL, _ sql: String) throws -> Int32 {
        var db: OpaquePointer?
        let rc = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil)
        defer { sqlite3_close(db) }
        try #require(rc == SQLITE_OK)
        try #require(sqlite3_exec(db, sql, nil, nil, nil) == SQLITE_OK)
        return sqlite3_changes(db)
    }

    static func scalar(_ url: URL, _ sql: String) throws -> Int32 {
        var db: OpaquePointer?
        let rc = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READONLY, nil)
        defer { sqlite3_close(db) }
        try #require(rc == SQLITE_OK)
        var statement: OpaquePointer?
        defer { sqlite3_finalize(statement) }
        try #require(sqlite3_prepare_v2(db, sql, -1, &statement, nil) == SQLITE_OK)
        try #require(sqlite3_step(statement) == SQLITE_ROW)
        return sqlite3_column_int(statement, 0)
    }

    static func count(_ url: URL, _ predicate: String = "1") throws -> Int32 {
        try scalar(url, "SELECT COUNT(*) FROM kg_facts WHERE \(predicate)")
    }

    static func fixtureSQL(_ file: String) throws -> String {
        let directory = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .deletingLastPathComponent().deletingLastPathComponent().appendingPathComponent("Fixtures")
        return try String(contentsOf: directory.appendingPathComponent(file), encoding: .utf8)
    }

    static func palace(at root: URL) throws -> URL {
        let palace = root.appendingPathComponent("palace-source", isDirectory: true)
        let chroma = palace.appendingPathComponent("palace", isDirectory: true)
        try FileManager.default.createDirectory(at: chroma, withIntermediateDirectories: true)
        for (file, target) in [
            ("UpgradePalaceFixtureChroma.sql", chroma.appendingPathComponent("chroma.sqlite3")),
            ("UpgradePalaceFixtureKG.sql", palace.appendingPathComponent("knowledge_graph.sqlite3")),
        ] {
            _ = try execute(target, fixtureSQL(file))
        }
        return palace
    }

    static func importPalace(_ palace: URL, into record: EstateRecord) async throws {
        let storage = try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(),
            backend: .sqlite(url: record.databaseURL, busyTimeout: 5.0)))
        let kit = GeniusLocusKit()
        var opened: EstateHandle?
        do {
            let handle = try await kit.open(storage: storage,
                owner: OwnerCredentials(ownerIdentifier: "upgrade-schema-step-order"), now: now)
            opened = handle
            try await kit.wireGLKSubstores(for: handle, backingStorage: storage,
                embeddingModels: [.deterministic], now: now)
            _ = try await PalaceBridge(kit: kit).importPalace(at: palace, into: handle, now: now)
            try await kit.close(handle)
            await storage.close()
        } catch {
            if let opened { try? await kit.close(opened) }
            await storage.close()
            throw error
        }
    }
}
#endif
