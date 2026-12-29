import PersistenceKitSchemaMigrations
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SQLCipher
import Testing

@Suite(.persistenceScratchDirectory)
struct SQLiteMigrateHLCColumnsIntegrationTests: WithIndicesDroppedFixture {
    @Test func upgradeStorageLayoutBackfillsHLCColumnsWithoutOpen() async throws {
        let directory = try PersistenceScratchDirectory.directory("migrate-hlc-columns")
        let migrated = directory.appendingPathComponent("migrated.sqlite")
        let opened = directory.appendingPathComponent("opened.sqlite")
        let fixture = """
            CREATE TABLE IF NOT EXISTS "_storagekit_audit" (
              "event_id" TEXT NOT NULL,
              "hlc" INTEGER NOT NULL,
              "estate_uuid" TEXT NOT NULL,
              "row_id" TEXT NOT NULL,
              "verb" TEXT NOT NULL,
              "before_adj" INTEGER,
              "before_op" INTEGER,
              "before_pv" INTEGER,
              "after_adj" INTEGER NOT NULL,
              "after_op" INTEGER NOT NULL,
              "after_pv" INTEGER NOT NULL,
              "before_udc" INTEGER,
              "before_qid" INTEGER,
              "after_udc" INTEGER NOT NULL,
              "after_qid" INTEGER NOT NULL,
              "actor" TEXT NOT NULL,
              "reason" TEXT,
              PRIMARY KEY ("event_id", "hlc")
            );
            CREATE INDEX IF NOT EXISTS "_storagekit_audit_row_hlc" ON "_storagekit_audit" ("row_id", "hlc");
            CREATE INDEX IF NOT EXISTS "_storagekit_audit_hlc" ON "_storagekit_audit" ("hlc");
            INSERT INTO "_storagekit_audit"
              ("event_id", "hlc", "estate_uuid", "row_id", "verb", "after_adj", "after_op",
               "after_pv", "after_udc", "after_qid", "actor", "reason") VALUES
              ('a', 1000, 'estate', 'row', 'update', 0, 0, 0, 0, 0, 'actor', NULL),
              ('b', 72059793061185488, 'estate', 'row', 'update', 0, 0, 0, 0, 0, 'actor', NULL),
              ('c', 9223370937466604821, 'estate', 'row', 'update', 0, 0, 0, 0, 0, 'actor', NULL);
            """
        for url in [migrated, opened] {
            var db: OpaquePointer?
            let result = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil)
            defer { sqlite3_close(db) }
            try #require(result == SQLITE_OK)
            try #require(sqlite3_exec(db, fixture, nil, nil, nil) == SQLITE_OK)
        }
        for (url, upgrade) in [(migrated, true), (opened, false)] {
            let storage = try SQLiteStorage(configuration: EstateConfiguration(
                estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5),
                encryptionConfig: .plaintext, cacheConfig: .disabled))
            do {
                _ = try await upgradeStorageLayout(of: storage, admission: mintSchemaUpgradeAdmission())
                if !upgrade { try await storage.open(schema: Self.schema) }
            } catch {
                await storage.close()
                throw error
            }
            await storage.close()
        }
        var db: OpaquePointer?
        let result = try SQLiteOpen.sqliteOpenV2(migrated.path, &db, SQLITE_OPEN_READONLY, nil)
        defer { sqlite3_close(db) }
        try #require(result == SQLITE_OK)
        var columns: [String] = []
        do {
            var statement: OpaquePointer?
            try #require(sqlite3_prepare_v2(db, "PRAGMA table_info('_storagekit_audit')", -1, &statement, nil) == SQLITE_OK)
            defer { sqlite3_finalize(statement) }
            while sqlite3_step(statement) == SQLITE_ROW {
                columns.append(String(cString: sqlite3_column_text(statement, 1)))
            }
        }
        for name in ["physical_time", "logical_count", "node_id"] {
            #expect(columns.contains(name), "Missing column \(name)")
        }
        do {
            var statement: OpaquePointer?
            try #require(sqlite3_prepare_v2(db, "SELECT count(*) FROM _storagekit_audit", -1, &statement, nil) == SQLITE_OK)
            defer { sqlite3_finalize(statement) }
            try #require(sqlite3_step(statement) == SQLITE_ROW)
            #expect(sqlite3_column_int(statement, 0) == 3)
        }
        do {
            var statement: OpaquePointer?
            try #require(sqlite3_prepare_v2(db, "SELECT name FROM sqlite_master WHERE type = 'index' AND name IN ('_storagekit_audit_row_chrono', '_storagekit_audit_chrono')", -1, &statement, nil) == SQLITE_OK)
            defer { sqlite3_finalize(statement) }
            var names: [String] = []
            while sqlite3_step(statement) == SQLITE_ROW {
                names.append(String(cString: sqlite3_column_text(statement, 0)))
            }
            #expect(names.contains("_storagekit_audit_row_chrono"))
            #expect(names.contains("_storagekit_audit_chrono"))
        }
        for (name, expected) in [
            ("_storagekit_audit_chrono", ["physical_time", "logical_count", "node_id"]),
            ("_storagekit_audit_row_chrono", ["row_id", "physical_time", "logical_count", "node_id"])
        ] {
            var statement: OpaquePointer?
            try #require(sqlite3_prepare_v2(db, "PRAGMA index_info('\(name)')", -1, &statement, nil) == SQLITE_OK)
            defer { sqlite3_finalize(statement) }
            var indexColumns: [String] = []
            while sqlite3_step(statement) == SQLITE_ROW {
                indexColumns.append(String(cString: sqlite3_column_text(statement, 2)))
            }
            #expect(indexColumns == expected, "Index \(name)")
        }
        guard ["physical_time", "logical_count", "node_id"].allSatisfy(columns.contains) else { return }
        func rows(_ database: OpaquePointer?) throws -> [String] {
            var statement: OpaquePointer?
            try #require(sqlite3_prepare_v2(database, "SELECT event_id, physical_time, logical_count, node_id FROM _storagekit_audit ORDER BY event_id", -1, &statement, nil) == SQLITE_OK)
            defer { sqlite3_finalize(statement) }
            var result: [String] = []
            while sqlite3_step(statement) == SQLITE_ROW {
                let id = String(cString: sqlite3_column_text(statement, 0))
                result.append("\(id):\(sqlite3_column_int64(statement, 1)):\(sqlite3_column_int64(statement, 2)):\(sqlite3_column_int64(statement, 3))")
            }
            return result
        }
        var openDB: OpaquePointer?
        let openResult = try SQLiteOpen.sqliteOpenV2(opened.path, &openDB, SQLITE_OPEN_READONLY, nil)
        defer { sqlite3_close(openDB) }
        try #require(openResult == SQLITE_OK)
        let migratedRows = try rows(db)
        #expect(migratedRows == ["a:1000:0:0", "b:2000:2:1", "c:123456789:65535:127"])
        #expect(migratedRows == (try rows(openDB)))
    }
}
