import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Foundation
import PersistenceKit
import SubstrateTypes
import Testing

extension PostgreSQLAuditLayoutTests {
    @Test(.freshPostgreSQLDatabase) func writesTheSharedLayout() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await withStorage(url) { storage in
            try await storage.open(schema: Self.schema)
            let event = Self.crossPortEvent(2)
            try await storage.auditLog.append(event)

            #expect(try await auditColumns(url) == Self.sharedAuditColumns)
            #expect(try await PostgreSQLTestDatabase.strings(
                "SELECT indexname::text FROM pg_indexes WHERE schemaname = 'moot' AND tablename = '_storagekit_audit' ORDER BY indexname",
                in: url) == Self.sharedAuditIndexes)
            #expect(try await PostgreSQLTestDatabase.strings(
                "SELECT event_id || ' ' || row_id || ' ' || hlc::text || ' ' || physical_time::text FROM moot._storagekit_audit",
                in: url) == ["\(event.eventID.uuidString) \(event.rowId.uuidString) \(Int64(bitPattern: event.hlc.packed)) \(event.hlc.physicalTime)"])
            #expect(fields(try await storage.auditLog.eventsForRow(event.rowId)) == fields([event]))
        }
    }

    @Test(.freshPostgreSQLDatabase) func iterateOrdersOnTheSplitHLCColumns() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await withStorage(url) { storage in
            try await storage.open(schema: Self.schema)
            let base = Self.crossPortEvent(1)
            func at(_ logical: Int32, node: Int32) -> AuditEvent {
                AuditEvent(eventID: UUID(), estateUuid: base.estateUuid, rowId: base.rowId,
                           hlc: HLC(physicalTime: 1_760_000_000_500, logicalCount: logical, nodeID: node),
                           verb: "store", beforeBitmaps: nil, afterBitmaps: (1, 2, 3), beforeLatticeAnchor: nil,
                           afterLatticeAnchor: LatticeAnchor(udcCode: 0, qidPointer: 0), actor: "swift")
            }
            let first = at(1, node: 9), second = at(2, node: 1)
            try await storage.auditLog.append(second)
            try await storage.auditLog.append(first)
            #expect(fields(try await storage.auditLog.iterate(after: nil, rowID: nil, limit: 10)) == fields([first, second]))
            #expect(fields(try await storage.auditLog.iterate(after: first.hlc, rowID: nil, limit: 10)) == fields([second]))
        }
    }

    @Test(.freshPostgreSQLDatabase) func packedLayoutAuditTableIsRefusedAtOpenAndLeftUnchanged() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await createPackedLayoutTable(url, withReason: true)
        let before = try await auditColumns(url)
        try await withStorage(url) { storage in
            let openError = await thrownStorageError { try await storage.open(schema: Self.schema) }
            #expect(openError == .storageLayoutRequiresMigration(storedVersion: 0, currentVersion: 1))
            #expect(try await auditColumns(url) == before)
            let error = await thrownStorageError { try await storage.migrate(to: Self.schema) }
            #expect(error == .storageLayoutRequiresMigration(storedVersion: 0, currentVersion: 1))
            #expect(try await auditColumns(url) == before)

            _ = try await PostgreSQLTestDatabase.strings(
                "CREATE TABLE moot._storagekit_meta (key TEXT PRIMARY KEY, value TEXT NOT NULL)", in: url)
            _ = try await PostgreSQLTestDatabase.strings("""
                INSERT INTO "moot"."_storagekit_meta" ("key","value") VALUES ('schema_version:persistence-kit-layout','1')
                """, in: url)
            do {
                try await storage.open(schema: Self.schema)
                Issue.record("open must refuse a packed-layout audit table")
            } catch StorageError.backendUnavailable(let reason) {
                #expect(reason.contains("mootx01 upgrade"))
                #expect(reason.contains("hlc_packed"))
            }
            #expect(try await auditColumns(url) == before)
            do {
                try await storage.migrate(to: Self.schema)
                Issue.record("migrate must refuse a packed-layout audit table")
            } catch StorageError.backendUnavailable(let reason) {
                #expect(reason.contains("hlc_packed"))
                #expect(reason.contains("mootx01 upgrade"))
            }
        }
        #expect(try await auditColumns(url) == before, "a refused open or migrate must not touch the table")
    }

    @Test(.freshPostgreSQLDatabase) func hlcColumnRoundTripsThroughPacked() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await withStorage(url) { storage in
            try await storage.open(schema: SchemaDeclaration(
                kitID: "PostgresHlcColumn", version: 1,
                tables: [TableDeclaration(name: "hlc_items", columns: [.text("id"), .hlc("stamp")], primaryKey: ["id"])]))
            let cases = [
                HLC(physicalTime: 1_000_000_000_123, logicalCount: 4_097, nodeID: -3),
                HLC(physicalTime: 65_537, logicalCount: 0, nodeID: 127),
                HLC(physicalTime: 0, logicalCount: 65_535, nodeID: -128),
            ]
            for (i, h) in cases.enumerated() {
                _ = try await storage.rowStore.insert(table: "hlc_items", values: ["id": .text("\(i)"), "stamp": .hlc(h)])
            }
            let rows = try await storage.rowStore.query(table: "hlc_items", where: nil,
                orderBy: [OrderClause(column: Column(table: "hlc_items", name: "id"), direction: .ascending)],
                limit: nil, offset: nil)
            for (i, h) in cases.enumerated() {
                guard case .hlc(let read)? = rows[i]["stamp"] else {
                    Issue.record("case \(i): expected an HLC, got \(String(describing: rows[i]["stamp"]))")
                    continue
                }
                #expect(read.packed == h.packed, "case \(i): the stored value is HLC.packed")
                #expect(read.physicalTime == h.physicalTime && read.logicalCount == h.logicalCount && read.nodeID == h.nodeID,
                        "case \(i): every field reads back")
            }
        }
    }
}
