// ApplyInbound commits each row's value write and its HLC bookkeeping in one
// transaction. A crash between the two could leave a committed value with stale
// or missing HLCs, and a later stale edit would then overwrite the newer value.
//
// Two kinds of proof. The split follows the audit-write atomicity tests in
// LocusKit's AuditAPITests.
//
//   1. Forced-failure tests run the exact write shapes ApplyInbound performs
//      inside storage.transaction and throw between the value write and the
//      HLC write. InMemoryStorage.transaction restores a pre-transaction snapshot
//      on any thrown error, so the value write is undone too.
//
//   2. Success-path tests call applyInbound directly and check that the value
//      row and its HLC bookkeeping are both present afterward.

import Testing
import Foundation
import CloudKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
import ConvergenceKit
@testable import ConvergenceKitCloudKit

@Suite("ApplyInbound — N1 atomicity (value write + HLC bookkeeping, one transaction)")
struct ApplyInboundAtomicityTests {

    // MARK: - Helpers

    func makeStorage() async throws -> any Storage {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory
        ))
        try await storage.open(schema: SchemaDeclaration(
            kitID: "TestKit",
            version: 1,
            tables: [
                TableDeclaration(
                    name: "items",
                    columns: [.uuid("id"), .text("note"), .bitmap("flags")],
                    primaryKey: ["id"]
                )
            ],
            indices: [],
            migrations: []
        ))
        try await CloudKitStateActor.ensureSyncMetaTable(storage: storage)
        return storage
    }

    let lwwTable = SyncedTable(
        name: "items", primaryKeyColumn: "id", conflictPolicy: .lastWriterWinsByHLC
    )
    let flwwTable = SyncedTable(
        name: "items", primaryKeyColumn: "id", conflictPolicy: .fieldLevelLWW
    )

    func makeUpsert(id: UUID, note: String, hlcTime: Int64, columnStamped: Bool = false) -> DecodedRecord {
        let hlc = HLC(physicalTime: hlcTime, logicalCount: 0, nodeID: 1)
        var record = DecodedRecord(
            table: "items",
            rowKey: id,
            values: ["id": .uuid(id), "note": .text(note), "flags": .bitmap(0)],
            syncMeta: SyncMeta(hlc: hlc, schemaVersion: 1, kitID: "TestKit")
        )
        if columnStamped {
            record.columnHLCs = ColumnHLCMap.stampAll(
                keys: ["id", "note", "flags"], hlc: PackedHLC(hlc))
        }
        return record
    }

    struct ForcedFailure: Error {}

    // MARK: - 1a. Forced-failure rollback — fieldLevelLWW value write + column-HLC write

    @Test("fieldLevelLWW: value upsert and column-HLC write roll back TOGETHER when the transaction fails between them")
    func fieldLevelLWW_forcedFailureBetweenValueAndColumnHLC_rollsBackBoth() async throws {
        let storage = try await makeStorage()
        let rowID = UUID()

        // Mirrors the statement order in ApplyInbound's .fieldLevelLWW transaction:
        // value upsert, then column-HLC write. The forced throw lands between them.
        do {
            try await storage.transaction(isolation: .serializable) { txn in
                _ = try await txn.rowStore.upsertSync(
                    table: "items",
                    values: ["id": .uuid(rowID), "note": .text("would-be-committed"), "flags": .bitmap(0)],
                    conflictColumns: ["id"]
                )
                // Simulated crash: the value write has landed, the column-HLC write has not.
                throw ForcedFailure()
            }
            Issue.record("expected ForcedFailure to propagate out of the transaction")
        } catch is ForcedFailure {
            // expected
        }

        // The value upsert must not be visible: the rollback undoes it with the rest.
        let rows = try await storage.rowStore.query(
            table: "items",
            where: .eq(Column(table: "items", name: "id"), .uuid(rowID))
        )
        #expect(rows.isEmpty,
                "value upsert must roll back when a later statement in the same transaction throws")

        // The column-HLC side table must also be empty; the rollback discards any partial write.
        let columnHLCs = try await ColumnHLCStore.readAll(
            from: storage, sideTable: CKSideSchema.syncMetaColsTable,
            tableName: "items", primaryKey: rowID)
        #expect(columnHLCs.isEmpty, "column-HLC bookkeeping must roll back along with the value write")
    }

    // MARK: - 1b. Forced-failure rollback — lastWriterWinsByHLC value write + row-HLC write

    @Test("lastWriterWinsByHLC: value upsert and row-HLC write roll back TOGETHER when the transaction fails between them")
    func lastWriterWinsByHLC_forcedFailureBetweenValueAndRowHLC_rollsBackBoth() async throws {
        let storage = try await makeStorage()
        let engine = CloudKitStateActor(containerIdentifier: nil)
        let rowID = UUID()

        do {
            try await storage.transaction(isolation: .serializable) { txn in
                _ = try await txn.rowStore.upsertSync(
                    table: "items",
                    values: ["id": .uuid(rowID), "note": .text("would-be-committed"), "flags": .bitmap(0)],
                    conflictColumns: ["id"]
                )
                // Simulated crash: the row HLC write (writeSyncHLC) has not run yet.
                throw ForcedFailure()
            }
            Issue.record("expected ForcedFailure to propagate out of the transaction")
        } catch is ForcedFailure {
            // expected
        }

        let rows = try await storage.rowStore.query(
            table: "items",
            where: .eq(Column(table: "items", name: "id"), .uuid(rowID))
        )
        #expect(rows.isEmpty,
                "value upsert must roll back when a later statement in the same transaction throws")

        // Verify the rolled-back attempt left no row-grain HLC: a fresh applyInbound must
        // treat this row as having no prior HLC, so its record is not stale-rejected.
        try await engine.applyInbound(
            makeUpsert(id: rowID, note: "first-real-write", hlcTime: 500),
            syncedTable: lwwTable, storage: storage)
        let loaded = try await storage.rowStore.query(
            table: "items", where: .eq(Column(table: "items", name: "id"), .uuid(rowID)))
        #expect(loaded.first?["note"] == .text("first-real-write"),
                "the rolled-back attempt must have left no trace — this write must be treated as the first ever HLC for the row (no stale-reject)")
    }

    // MARK: - 1c. Forced-failure rollback — lastWriterWinsByHLC tombstone (delete + tombstone-HLC write)

    @Test("lastWriterWinsByHLC tombstone: delete and tombstone-HLC write roll back TOGETHER when the transaction fails between them")
    func lastWriterWinsByHLC_tombstone_forcedFailureBetweenDeleteAndTombstoneHLC_rollsBackBoth() async throws {
        let storage = try await makeStorage()
        let engine = CloudKitStateActor(containerIdentifier: nil)
        let rowID = UUID()

        // Seed a real row through the production path.
        try await engine.applyInbound(
            makeUpsert(id: rowID, note: "seed", hlcTime: 100),
            syncedTable: lwwTable, storage: storage)

        let predicate = StoragePredicate.eq(Column(table: "items", name: "id"), .uuid(rowID))
        do {
            try await storage.transaction(isolation: .serializable) { txn in
                _ = try await txn.rowStore.deleteSync(table: "items", where: predicate)
                // Simulated crash: the tombstone HLC write (writeTombstoneHLC) has not run yet.
                throw ForcedFailure()
            }
            Issue.record("expected ForcedFailure to propagate out of the transaction")
        } catch is ForcedFailure {
            // expected
        }

        // The row must survive: the rollback undoes the delete.
        let rows = try await storage.rowStore.query(table: "items", where: predicate)
        #expect(rows.count == 1, "delete must roll back when a later statement in the same transaction throws")
        #expect(rows.first?["note"] == .text("seed"), "surviving row must be the original, untouched value")
    }

    // MARK: - 2a. Success path — fieldLevelLWW: value + column HLC + row HLC all present after one commit

    @Test("fieldLevelLWW success path: value row, column HLCs, and row-grain HLC are all present after one applyInbound commit")
    func fieldLevelLWW_successPath_valueAndBothHLCLayersPresent() async throws {
        let storage = try await makeStorage()
        let engine = CloudKitStateActor(containerIdentifier: nil)
        let rowID = UUID()

        try await engine.applyInbound(
            makeUpsert(id: rowID, note: "flww-value", hlcTime: 500, columnStamped: true),
            syncedTable: flwwTable, storage: storage)

        // 1. Value row present.
        let rows = try await storage.rowStore.query(
            table: "items", where: .eq(Column(table: "items", name: "id"), .uuid(rowID)))
        #expect(rows.first?["note"] == .text("flww-value"), "value row must be present after commit")

        // 2. Column-HLC side table populated.
        let columnHLCs = try await ColumnHLCStore.readAll(
            from: storage, sideTable: CKSideSchema.syncMetaColsTable,
            tableName: "items", primaryKey: rowID)
        #expect(!columnHLCs.isEmpty, "column-HLC bookkeeping must be present after commit")
        #expect(columnHLCs.entries["note"] != nil, "note column's HLC must be recorded")

        // 3. Row-grain HLC side table populated (_ck_sync_meta).
        let syncMetaRows = try await storage.rowStore.query(
            table: CKSideSchema.syncMetaTable,
            where: .and([
                .eq(Column(table: CKSideSchema.syncMetaTable, name: "table_name"), .text("items")),
                .eq(Column(table: CKSideSchema.syncMetaTable, name: "primary_key"), .text(rowID.uuidString))
            ])
        )
        #expect(syncMetaRows.count == 1, "row-grain HLC bookkeeping must be present after commit")
    }

    // MARK: - 2b. Success path — lastWriterWinsByHLC: value + row HLC present after one commit

    @Test("lastWriterWinsByHLC success path: value row and row-grain HLC are both present after one applyInbound commit")
    func lastWriterWinsByHLC_successPath_valueAndRowHLCPresent() async throws {
        let storage = try await makeStorage()
        let engine = CloudKitStateActor(containerIdentifier: nil)
        let rowID = UUID()

        try await engine.applyInbound(
            makeUpsert(id: rowID, note: "lww-value", hlcTime: 500),
            syncedTable: lwwTable, storage: storage)

        let rows = try await storage.rowStore.query(
            table: "items", where: .eq(Column(table: "items", name: "id"), .uuid(rowID)))
        #expect(rows.first?["note"] == .text("lww-value"), "value row must be present after commit")

        let syncMetaRows = try await storage.rowStore.query(
            table: CKSideSchema.syncMetaTable,
            where: .and([
                .eq(Column(table: CKSideSchema.syncMetaTable, name: "table_name"), .text("items")),
                .eq(Column(table: CKSideSchema.syncMetaTable, name: "primary_key"), .text(rowID.uuidString))
            ])
        )
        #expect(syncMetaRows.count == 1, "row-grain HLC bookkeeping must be present after commit")

        // A stale re-apply must still be rejected, which shows the transaction
        // persisted a real HLC rather than a placeholder.
        try await engine.applyInbound(
            makeUpsert(id: rowID, note: "stale-should-be-rejected", hlcTime: 1),
            syncedTable: lwwTable, storage: storage)
        let afterStale = try await storage.rowStore.query(
            table: "items", where: .eq(Column(table: "items", name: "id"), .uuid(rowID)))
        #expect(afterStale.first?["note"] == .text("lww-value"),
                "stale inbound record must be rejected by the HLC persisted via the transactional write")
    }
}
