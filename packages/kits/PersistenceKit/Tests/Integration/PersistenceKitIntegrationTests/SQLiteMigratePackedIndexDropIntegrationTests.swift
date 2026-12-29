import PersistenceKitSchemaMigrations
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SQLCipher
import Testing

@Suite(.persistenceScratchDirectory)
struct SQLiteMigratePackedIndexDropIntegrationTests: WithIndicesDroppedFixture {
    @Test func upgradeStorageLayoutDropsPackedIndicesWithoutOpen() async throws {
        let url = try PersistenceScratchDirectory.directory("migrate-packed-index-drop")
            .appendingPathComponent("estate.sqlite")
        do {
            var db: OpaquePointer?
            let opened = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil)
            defer { sqlite3_close(db) }
            try #require(opened == SQLITE_OK)
            let sql = """
                CREATE TABLE "_storagekit_audit" (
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
                CREATE INDEX "_storagekit_audit_row_hlc" ON "_storagekit_audit" ("row_id", "hlc");
                CREATE INDEX "_storagekit_audit_hlc" ON "_storagekit_audit" ("hlc");
                INSERT INTO "_storagekit_audit"
                  ("event_id", "hlc", "estate_uuid", "row_id", "verb", "after_adj", "after_op",
                   "after_pv", "after_udc", "after_qid", "actor", "reason")
                  VALUES ('event', 1, 'estate', 'row', 'update', 0, 0, 0, 0, 0, 'actor', 'reason');
                """
            try #require(sqlite3_exec(db, sql, nil, nil, nil) == SQLITE_OK)
        }
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5),
            encryptionConfig: .plaintext, cacheConfig: .disabled))
        do {
            _ = try await upgradeStorageLayout(of: storage, admission: mintSchemaUpgradeAdmission())
        } catch {
            await storage.close()
            throw error
        }
        await storage.close()
        var db: OpaquePointer?
        let opened = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READONLY, nil)
        defer { sqlite3_close(db) }
        try #require(opened == SQLITE_OK)
        do {
            var statement: OpaquePointer?
            try #require(sqlite3_prepare_v2(db, "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = '_storagekit_audit'", -1, &statement, nil) == SQLITE_OK)
            defer { sqlite3_finalize(statement) }
            try #require(sqlite3_step(statement) == SQLITE_ROW)
            #expect(sqlite3_column_int(statement, 0) == 1)
        }
        do {
            var statement: OpaquePointer?
            try #require(sqlite3_prepare_v2(db, "SELECT count(*) FROM _storagekit_audit", -1, &statement, nil) == SQLITE_OK)
            defer { sqlite3_finalize(statement) }
            try #require(sqlite3_step(statement) == SQLITE_ROW)
            #expect(sqlite3_column_int(statement, 0) == 1)
        }
        var statement: OpaquePointer?
        try #require(sqlite3_prepare_v2(db, "SELECT name FROM sqlite_master WHERE type = 'index' AND name IN ('_storagekit_audit_row_hlc', '_storagekit_audit_hlc')", -1, &statement, nil) == SQLITE_OK)
        defer { sqlite3_finalize(statement) }
        var names: [String] = []
        while sqlite3_step(statement) == SQLITE_ROW {
            names.append(String(cString: sqlite3_column_text(statement, 0)))
        }
        #expect(!names.contains("_storagekit_audit_row_hlc"))
        #expect(!names.contains("_storagekit_audit_hlc"))
    }
}
