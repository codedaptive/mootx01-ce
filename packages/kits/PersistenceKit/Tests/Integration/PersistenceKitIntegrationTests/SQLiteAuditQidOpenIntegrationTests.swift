import PersistenceKitSchemaMigrations
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SQLCipher
import SubstrateTypes
import Testing

@Suite(.persistenceScratchDirectory)
struct SQLiteAuditQidOpenIntegrationTests: WithIndicesDroppedFixture {
    @Test func upgradedStoreAppendsAndReadsQidsOnAPreSplitHLCSQLiteAuditTable() async throws {
        let directory = try PersistenceScratchDirectory.directory("audit-qid-open")
        let url = directory.appendingPathComponent("estate.sqlite")
        do {
            var db: OpaquePointer?
            let opened = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil)
            defer { sqlite3_close(db) }
            try #require(opened == SQLITE_OK)
            // The historical Swift SQLite audit table and its indices, from before the split HLC columns.
            let sql = """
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
                """
            try #require(sqlite3_exec(db, sql, nil, nil, nil) == SQLITE_OK)
        }

        let estateID = UUID()
        let rowID = UUID()
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: estateID, backend: .sqlite(url: url, busyTimeout: 5),
            encryptionConfig: .plaintext, cacheConfig: .disabled))
        do {
            _ = try await upgradeStorageLayout(of: storage, admission: mintSchemaUpgradeAdmission())
            try await storage.open(schema: Self.schema)
            try await storage.auditLog.append(AuditEvent(
                estateUuid: estateID, rowId: rowID,
                hlc: HLC(physicalTime: 1234, logicalCount: 1, nodeID: 2), verb: "update",
                beforeBitmaps: nil, afterBitmaps: (0, 0, 0),
                beforeLatticeAnchor: LatticeAnchor(udcCode: 11, qidPointer: 12345),
                afterLatticeAnchor: LatticeAnchor(udcCode: 22, qidPointer: 67890),
                actor: "test"))
            let events = try await storage.auditLog.eventsForRow(rowID)
            try #require(events.count == 1)
            #expect(events[0].beforeLatticeAnchor?.qidPointer == 12345)
            #expect(events[0].afterLatticeAnchor.qidPointer == 67890)
        } catch {
            await storage.close()
            throw error
        }
        await storage.close()
    }
}
