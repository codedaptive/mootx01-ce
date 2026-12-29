import PersistenceKitSchemaMigrations
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SQLCipher
import SubstrateTypes
import Testing

@Suite(.persistenceScratchDirectory)
struct SQLiteLongNameAuditIntegrationTests: WithIndicesDroppedFixture {
    @Test(arguments: [1, 2, 3, 4, 5])
    func preservesLongNameAuditRows(_ layout: Int) async throws {
        let url = try PersistenceScratchDirectory.directory("long-audit-\(layout)")
            .appendingPathComponent("estate.sqlite")
        let estate = try #require(UUID(uuidString: "AAAAAAAA-AAAA-AAAA-AAAA-AAAAAAAAAAAA"))
        let row = try #require(UUID(uuidString: "BBBBBBBB-BBBB-BBBB-BBBB-BBBBBBBBBBBB"))
        let firstID = try #require(UUID(uuidString: "CCCCCCCC-CCCC-CCCC-CCCC-CCCCCCCCCCCC"))
        let secondID = try #require(UUID(uuidString: "DDDDDDDD-DDDD-DDDD-DDDD-DDDDDDDDDDDD"))
        let thirdID = try #require(UUID(uuidString: "EEEEEEEE-EEEE-EEEE-EEEE-EEEEEEEEEEEE"))
        let hasReason = layout == 2 || layout == 3
        let hasQid = layout == 3
        do {
            var db: OpaquePointer?
            let opened = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil)
            defer { sqlite3_close(db) }
            try #require(opened == SQLITE_OK)
            let sql = """
                CREATE TABLE IF NOT EXISTS "_storagekit_audit" (
                  "event_id" TEXT NOT NULL, "hlc" INTEGER NOT NULL,
                  "physical_time" INTEGER NOT NULL, "logical_count" INTEGER NOT NULL, "node_id" INTEGER NOT NULL,
                  "estate_uuid" TEXT NOT NULL, "row_id" TEXT NOT NULL, "verb" TEXT NOT NULL,
                  "before_adjective" INTEGER, "before_operational" INTEGER, "before_provenance" INTEGER,
                  "after_adjective" INTEGER NOT NULL, "after_operational" INTEGER NOT NULL,
                  "after_provenance" INTEGER NOT NULL, "before_lattice_anchor" INTEGER,
                  "after_lattice_anchor" INTEGER NOT NULL,
                  \(layout == 5 ? "\"after_adj\" INTEGER," : "")
                  \(hasQid ? "\"before_lattice_qid\" INTEGER, \"after_lattice_qid\" INTEGER NOT NULL DEFAULT 0," : "")
                  "actor" TEXT NOT NULL, \(hasReason ? "\"reason\" TEXT," : "")
                  PRIMARY KEY ("event_id", "hlc")
                );
                CREATE INDEX IF NOT EXISTS "_storagekit_audit_row_hlc" ON "_storagekit_audit" ("row_id", "hlc");
                INSERT INTO "_storagekit_audit" (event_id, hlc, physical_time, logical_count, node_id,
                  estate_uuid, row_id, verb, before_adjective, before_operational, before_provenance,
                  after_adjective, after_operational, after_provenance, before_lattice_anchor, after_lattice_anchor,
                  actor \(hasReason ? ", reason" : "") \(hasQid ? ", before_lattice_qid, after_lattice_qid" : ""))
                VALUES
                  ('\(firstID.uuidString)', (1 << 56) | (1 << 40) | 100, 100, 1, 1,
                   '\(estate.uuidString)', '\(row.uuidString)', 'create', NULL, NULL, NULL, 11, 12, 13, NULL, 14,
                   'alice' \(hasReason ? ", 'first reason'" : "") \(hasQid ? ", NULL, 15" : "")),
                  ('\(secondID.uuidString)', (2 << 56) | (2 << 40) | 200, 200, 2, 2,
                   '\(estate.uuidString)', '\(row.uuidString)', 'update', 21, 22, 23, 24, 25, 26, 27, 28,
                   'bob' \(hasReason ? ", NULL" : "") \(hasQid ? ", 29, 30" : ""));
                """
            try #require(sqlite3_exec(db, sql, nil, nil, nil) == SQLITE_OK)
        }
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: estate, backend: .sqlite(url: url, busyTimeout: 5),
            encryptionConfig: .plaintext, cacheConfig: .disabled))
        if layout == 5 {
            var failed = false
            do { _ = try await upgradeStorageLayout(of: storage, admission: mintSchemaUpgradeAdmission()) } catch {
                failed = true
                #expect(String(describing: error).contains("duplicate column name"))
            }
            #expect(failed)
            await storage.close()
            var db: OpaquePointer?
            try #require(try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READONLY, nil) == SQLITE_OK)
            defer { sqlite3_close(db) }
            var columns: OpaquePointer?
            try #require(sqlite3_prepare_v2(db, "PRAGMA table_info(\"_storagekit_audit\")", -1, &columns, nil) == SQLITE_OK)
            defer { sqlite3_finalize(columns) }
            var names: Set<String> = []
            while sqlite3_step(columns) == SQLITE_ROW { names.insert(String(cString: sqlite3_column_text(columns, 1))) }
            #expect(names.isSuperset(of: ["before_adjective", "before_operational", "before_provenance", "after_adj"]))
            #expect(names.isDisjoint(with: ["before_adj", "before_op", "before_pv"]))
            var rows: OpaquePointer?
            let query = """
                SELECT COUNT(*), SUM(CASE WHEN estate_uuid = '\(estate.uuidString)' AND row_id = '\(row.uuidString)'
                  AND after_adj IS NULL AND (
                    (event_id = '\(firstID.uuidString)' AND hlc = ((1 << 56) | (1 << 40) | 100)
                     AND physical_time = 100 AND logical_count = 1 AND node_id = 1 AND verb = 'create'
                     AND before_adjective IS NULL AND before_operational IS NULL AND before_provenance IS NULL
                     AND after_adjective = 11 AND after_operational = 12 AND after_provenance = 13
                     AND before_lattice_anchor IS NULL AND after_lattice_anchor = 14 AND actor = 'alice') OR
                    (event_id = '\(secondID.uuidString)' AND hlc = ((2 << 56) | (2 << 40) | 200)
                     AND physical_time = 200 AND logical_count = 2 AND node_id = 2 AND verb = 'update'
                     AND before_adjective = 21 AND before_operational = 22 AND before_provenance = 23
                     AND after_adjective = 24 AND after_operational = 25 AND after_provenance = 26
                     AND before_lattice_anchor = 27 AND after_lattice_anchor = 28 AND actor = 'bob')
                  ) THEN 1 ELSE 0 END) FROM "_storagekit_audit"
                """
            try #require(sqlite3_prepare_v2(db, query, -1, &rows, nil) == SQLITE_OK)
            defer { sqlite3_finalize(rows) }
            try #require(sqlite3_step(rows) == SQLITE_ROW)
            #expect(sqlite3_column_int(rows, 0) == 2 && sqlite3_column_int(rows, 1) == 2)
            return
        }
        do {
            _ = try await upgradeStorageLayout(of: storage, admission: mintSchemaUpgradeAdmission())
            if layout != 4 {
                try await storage.open(schema: Self.schema)
            }
            let events = try await storage.auditLog.eventsForRow(row)
            try #require(events.count == 2)
            let first = try #require(events.first { $0.eventID == firstID })
            let second = try #require(events.first { $0.eventID == secondID })
            #expect(first.estateUuid == estate && first.rowId == row)
            #expect(first.hlc == HLC(physicalTime: 100, logicalCount: 1, nodeID: 1))
            #expect(first.verb == "create" && first.actor == "alice")
            #expect(first.beforeBitmaps == nil && first.beforeLatticeAnchor == nil)
            #expect(first.afterBitmaps.adjective == 11 && first.afterBitmaps.operational == 12 && first.afterBitmaps.provenance == 13)
            #expect(first.afterLatticeAnchor.udcCode == 14 && first.afterLatticeAnchor.qidPointer == (hasQid ? 15 : 0))
            #expect(first.reason == (hasReason ? "first reason" : nil))
            #expect(second.estateUuid == estate && second.rowId == row)
            #expect(second.hlc == HLC(physicalTime: 200, logicalCount: 2, nodeID: 2))
            #expect(second.verb == "update" && second.actor == "bob" && second.reason == nil)
            #expect(second.beforeBitmaps?.adjective == 21 && second.beforeBitmaps?.operational == 22 && second.beforeBitmaps?.provenance == 23)
            #expect(second.afterBitmaps.adjective == 24 && second.afterBitmaps.operational == 25 && second.afterBitmaps.provenance == 26)
            #expect(second.beforeLatticeAnchor?.udcCode == 27 && second.beforeLatticeAnchor?.qidPointer == (hasQid ? 29 : 0))
            #expect(second.afterLatticeAnchor.udcCode == 28 && second.afterLatticeAnchor.qidPointer == (hasQid ? 30 : 0))
            try await storage.auditLog.append(AuditEvent(
                eventID: thirdID, estateUuid: estate, rowId: row,
                hlc: HLC(physicalTime: 300, logicalCount: 3, nodeID: 3), verb: "append",
                beforeBitmaps: (31, 32, 33), afterBitmaps: (34, 35, 36),
                beforeLatticeAnchor: LatticeAnchor(udcCode: 37, qidPointer: 38),
                afterLatticeAnchor: LatticeAnchor(udcCode: 39, qidPointer: 40), actor: "carol", reason: "new reason"))
            let after = try await storage.auditLog.eventsForRow(row)
            try #require(after.count == 3)
            let appended = try #require(after.first { $0.eventID == thirdID })
            #expect(appended.estateUuid == estate && appended.rowId == row)
            #expect(appended.hlc == HLC(physicalTime: 300, logicalCount: 3, nodeID: 3))
            #expect(appended.verb == "append" && appended.actor == "carol" && appended.reason == "new reason")
            #expect(appended.beforeBitmaps?.adjective == 31 && appended.beforeBitmaps?.operational == 32 && appended.beforeBitmaps?.provenance == 33)
            #expect(appended.afterBitmaps.adjective == 34 && appended.afterBitmaps.operational == 35 && appended.afterBitmaps.provenance == 36)
            #expect(appended.beforeLatticeAnchor?.udcCode == 37 && appended.beforeLatticeAnchor?.qidPointer == 38)
            #expect(appended.afterLatticeAnchor.udcCode == 39 && appended.afterLatticeAnchor.qidPointer == 40)
        } catch {
            await storage.close()
            throw error
        }
        await storage.close()
    }
}
