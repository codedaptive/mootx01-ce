import PersistenceKitSchemaMigrations
import Foundation
import Testing
import SubstrateTypes
import PersistenceKit
import PersistenceKitSQLite
import SQLCipher
import PersistenceKitTestSupport

@Suite("SQLite cross-port audit column order", .persistenceScratchDirectory)
struct SQLiteAuditColumnOrderTests {
    @Test("Rust-created audit table preserves fields through iteration and row history")
    func rustOrderAuditReads() async throws {
        let directory = try PersistenceScratchDirectory.directory("audit-rust-order")
        let url = directory.appendingPathComponent("estate.sqlite")
        let estateID = UUID(uuidString: "212CE35A-4BE6-4173-B730-D17D276C0FEE")!
        let rowID = UUID(uuidString: "4876A1F5-01BA-42B5-BA5D-3B4DAAF713E1")!
        let eventID = UUID(uuidString: "8134C32C-8B26-80BA-03AA-6672978A9868")!
        let firstHLC = HLC(physicalTime: 1_790_107_710_440, logicalCount: 3, nodeID: 712_434_175)

        try createRustFixture(url, sql: """
            CREATE TABLE "_storagekit_audit" (
              "event_id" TEXT NOT NULL,
              "hlc" INTEGER NOT NULL,
              "physical_time" INTEGER NOT NULL,
              "logical_count" INTEGER NOT NULL,
              "node_id" INTEGER NOT NULL,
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
              "after_udc" INTEGER NOT NULL,
              "before_qid" INTEGER,
              "after_qid" INTEGER NOT NULL DEFAULT 0,
              "actor" TEXT NOT NULL,
              "reason" TEXT,
              PRIMARY KEY ("event_id", "hlc")
            );
            INSERT INTO "_storagekit_audit" VALUES (
              '\(eventID.uuidString)', \(Int64(bitPattern: firstHLC.packed)),
              \(firstHLC.physicalTime), \(firstHLC.logicalCount), \(firstHLC.nodeID),
              '\(estateID.uuidString)', '\(rowID.uuidString)', 'refine',
              11, 12, 13, 21, 22, 23, 101, 201, 102, 202,
              'rust-fixture', 'cross-port history'
            );
            """)
        let storage = try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(),
            backend: .sqlite(url: url, busyTimeout: 5)))
        do {
            _ = try await upgradeStorageLayout(of: storage, admission: mintSchemaUpgradeAdmission())
            try await storage.open(schema: SchemaDeclaration(kitID: "AuditColumnOrder", version: 1, tables: []))
            let second = AuditEvent(estateUuid: estateID, rowId: rowID,
                hlc: HLC(physicalTime: firstHLC.physicalTime + 1, logicalCount: 0, nodeID: 2),
                verb: "store", beforeBitmaps: nil, afterBitmaps: (31, 32, 33),
                beforeLatticeAnchor: nil, afterLatticeAnchor: LatticeAnchor(udcCode: 301, qidPointer: 302),
                actor: "swift-writer")
            let otherRow = AuditEvent(estateUuid: estateID, rowId: UUID(),
                hlc: HLC(physicalTime: firstHLC.physicalTime, logicalCount: 4, nodeID: 1),
                verb: "capture", beforeBitmaps: nil, afterBitmaps: (41, 42, 43),
                beforeLatticeAnchor: nil, afterLatticeAnchor: LatticeAnchor(udcCode: 401, qidPointer: 402),
                actor: "swift-writer")
            try await storage.auditLog.appendBatch([second, otherRow])
            let all = try await storage.auditLog.iterate(after: nil, rowID: nil, limit: 10)
            #expect(all.map(\.eventID) == [eventID, otherRow.eventID, second.eventID])
            let first = try #require(all.first)
            #expect(first.estateUuid == estateID)
            #expect(first.rowId == rowID)
            #expect(first.hlc == firstHLC)
            #expect(first.verb == "refine")
            #expect(first.beforeBitmaps?.adjective == 11)
            #expect(first.beforeBitmaps?.operational == 12)
            #expect(first.beforeBitmaps?.provenance == 13)
            #expect(first.afterBitmaps.adjective == 21)
            #expect(first.afterBitmaps.operational == 22)
            #expect(first.afterBitmaps.provenance == 23)
            #expect(first.beforeLatticeAnchor == LatticeAnchor(udcCode: 101, qidPointer: 102))
            #expect(first.afterLatticeAnchor == LatticeAnchor(udcCode: 201, qidPointer: 202))
            #expect(first.actor == "rust-fixture")
            #expect(first.reason == "cross-port history")

            let tail = try await storage.auditLog.iterate(after: firstHLC, rowID: nil, limit: 10)
            #expect(tail.map(\.eventID) == [otherRow.eventID, second.eventID])
            let selected = try await storage.auditLog.iterate(after: firstHLC, rowID: rowID, limit: 10)
            #expect(selected.map(\.eventID) == [second.eventID])
            let history = try await storage.auditLog.eventsForRow(rowID)
            #expect(history.map(\.eventID) == [eventID, second.eventID])
            #expect(history.map(\.hlc) == [firstHLC, second.hlc])
            #expect(history.allSatisfy { $0.estateUuid == estateID && $0.rowId == rowID })
            let latest = try #require(history.last)
            #expect(latest.beforeBitmaps == nil)
            #expect(latest.beforeLatticeAnchor == nil)
            #expect(latest.afterLatticeAnchor == second.afterLatticeAnchor)
            #expect(latest.actor == "swift-writer")
            #expect(latest.reason == nil)
            await storage.close()
        } catch {
            await storage.close()
            throw error
        }
    }

    private func createRustFixture(_ url: URL, sql: String) throws {
        var db: OpaquePointer?
        let opened = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil)
        defer { sqlite3_close(db) }
        guard opened == SQLITE_OK, let db else {
            throw StorageError.backendError(underlying: "Cannot create cross-port audit fixture: \(opened)")
        }
        var error: UnsafeMutablePointer<CChar>?
        let result = sqlite3_exec(db, sql, nil, nil, &error)
        guard result == SQLITE_OK else {
            let detail = error.map { String(cString: $0) } ?? "SQLite fixture failed"
            sqlite3_free(error)
            throw StorageError.backendError(underlying: detail)
        }
    }
}
