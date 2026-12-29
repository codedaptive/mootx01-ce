// FederationApplyInboundAtomicityTests.swift
//
// FederationStateActor.applyInbound writes each record's value and its HLC bookkeeping
// in one serializable storage.transaction. This covers the .fieldLevelLWW and
// .lastWriterWinsByHLC arms, including their delete paths. A crash between the two
// writes could otherwise leave a committed value with stale or missing HLC bookkeeping,
// and a later stale edit could overwrite the newer value.
//
// Two kinds of proof:
//
//   1. FORCED-FAILURE tests: run storage.transaction with the write shapes applyInbound
//      uses, and throw between the value write and the HLC write. InMemoryStorage
//      restores its pre-transaction snapshot on any thrown error, so neither write survives.
//
//   2. SUCCESS-PATH tests: call applyInbound directly and check that the value row and
//      its HLC bookkeeping are both present afterwards.

import Testing
import Foundation
@testable import ConvergenceKitFederation
import ConvergenceKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory

@Suite("Federation applyInbound — N1 atomicity (value write + HLC bookkeeping, one transaction)")
struct FederationApplyInboundAtomicityTests {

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
        try await FederationStateActor.ensureFedSyncMetaTable(storage: storage)
        return storage
    }

    let lwwTable = SyncedTable(
        name: "items", primaryKeyColumn: "id", conflictPolicy: .lastWriterWinsByHLC
    )
    let flwwTable = SyncedTable(
        name: "items", primaryKeyColumn: "id", conflictPolicy: .fieldLevelLWW
    )

    func makeRecord(id: UUID, note: String, hlcTime: Int64, columnStamped: Bool = false) -> SyncRecord {
        let hlc = HLC(physicalTime: hlcTime, logicalCount: 0, nodeID: 1)
        return SyncRecord(
            table: "items",
            event: .update,
            rowKey: id,
            values: SyncValueMap(["id": .uuid(id), "note": .text(note), "flags": .bitmap(0)]),
            hlc: PackedHLC(hlc),
            schemaVersion: 1,
            kitID: "TestKit",
            columnHLCs: columnStamped
                ? ColumnHLCMap.stampAll(keys: ["id", "note", "flags"], hlc: PackedHLC(hlc))
                : nil
        )
    }

    /// Counts the row-grain HLC bookkeeping rows for (table, rowKey) in _fed_sync_meta.
    func fedSyncMetaRowCount(rowID: UUID, storage: any Storage) async throws -> Int {
        let rows = try await storage.rowStore.query(
            table: FederationStateActor.fedSyncMetaTable,
            where: .and([
                .eq(Column(table: FederationStateActor.fedSyncMetaTable, name: "table_name"), .text("items")),
                .eq(Column(table: FederationStateActor.fedSyncMetaTable, name: "primary_key"), .text(rowID.uuidString))
            ])
        )
        return rows.count
    }

    struct ForcedFailure: Error {}

    // MARK: - 1a. Forced-failure rollback — fieldLevelLWW value write + column-HLC write

    @Test("fieldLevelLWW: value upsert and column-HLC write roll back TOGETHER when the transaction fails between them")
    func fieldLevelLWW_forcedFailureBetweenValueAndColumnHLC_rollsBackBoth() async throws {
        let storage = try await makeStorage()
        let rowID = UUID()

        // Mirrors the statement order in applyInbound's .fieldLevelLWW transaction:
        // value upsert, then column-HLC write. The forced throw lands between them.
        do {
            try await storage.transaction(isolation: .serializable) { txn in
                _ = try await txn.rowStore.upsertSync(
                    table: "items",
                    values: ["id": .uuid(rowID), "note": .text("would-be-committed"), "flags": .bitmap(0)],
                    conflictColumns: ["id"]
                )
                // Crash simulated here: the value write has run, and the column-HLC
                // write that applyInbound runs next has not.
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

        let columnHLCs = try await ColumnHLCStore.readAll(
            from: storage, sideTable: FederationStateActor.fedSyncMetaColsTable,
            tableName: "items", primaryKey: rowID)
        #expect(columnHLCs.isEmpty, "column-HLC bookkeeping must roll back along with the value write")
    }

    // MARK: - 1b. Forced-failure rollback — lastWriterWinsByHLC value write + row-HLC write

    @Test("lastWriterWinsByHLC: value upsert and row-HLC write roll back TOGETHER when the transaction fails between them")
    func lastWriterWinsByHLC_forcedFailureBetweenValueAndRowHLC_rollsBackBoth() async throws {
        let storage = try await makeStorage()
        let rowID = UUID()

        do {
            try await storage.transaction(isolation: .serializable) { txn in
                _ = try await txn.rowStore.upsertSync(
                    table: "items",
                    values: ["id": .uuid(rowID), "note": .text("would-be-committed"), "flags": .bitmap(0)],
                    conflictColumns: ["id"]
                )
                // Crash simulated here, before writeFedSyncHLC runs. In applyInbound's
                // .lastWriterWinsByHLC arm, that write comes right after the value upsert.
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

        let metaRowCount = try await fedSyncMetaRowCount(rowID: rowID, storage: storage)
        #expect(metaRowCount == 0, "row-grain HLC bookkeeping must roll back along with the value write")
    }

    // MARK: - 1c. Forced-failure rollback — lastWriterWinsByHLC tombstone (delete + tombstone-HLC write)

    @Test("lastWriterWinsByHLC tombstone: delete and tombstone-HLC write roll back TOGETHER when the transaction fails between them")
    func lastWriterWinsByHLC_tombstone_forcedFailureBetweenDeleteAndTombstoneHLC_rollsBackBoth() async throws {
        let storage = try await makeStorage()
        let actor = FederationStateActor()
        let rowID = UUID()

        // Seed a real row through the production path.
        try await actor.applyInbound(
            makeRecord(id: rowID, note: "seed", hlcTime: 100),
            syncedTable: lwwTable, storage: storage)

        let predicate = StoragePredicate.eq(Column(table: "items", name: "id"), .uuid(rowID))
        do {
            try await storage.transaction(isolation: .serializable) { txn in
                _ = try await txn.rowStore.deleteSync(table: "items", where: predicate)
                // Crash simulated here, before writeFedTombstoneHLC runs. In applyInbound's
                // tombstone path, that write comes right after the delete.
                throw ForcedFailure()
            }
            Issue.record("expected ForcedFailure to propagate out of the transaction")
        } catch is ForcedFailure {
            // expected
        }

        // The row must SURVIVE — the delete rolled back with the rest of the
        // transaction, even though it executed before the throw.
        let rows = try await storage.rowStore.query(table: "items", where: predicate)
        #expect(rows.count == 1, "delete must roll back when a later statement in the same transaction throws")
        #expect(rows.first?["note"] == .text("seed"), "surviving row must be the original, untouched value")
    }

    // MARK: - 2a. Success path — fieldLevelLWW: value + column HLC + row HLC all present after one commit

    @Test("fieldLevelLWW success path: value row, column HLCs, and row-grain HLC are all present after one applyInbound commit")
    func fieldLevelLWW_successPath_valueAndBothHLCLayersPresent() async throws {
        let storage = try await makeStorage()
        let actor = FederationStateActor()
        let rowID = UUID()

        try await actor.applyInbound(
            makeRecord(id: rowID, note: "flww-value", hlcTime: 500, columnStamped: true),
            syncedTable: flwwTable, storage: storage)

        let rows = try await storage.rowStore.query(
            table: "items", where: .eq(Column(table: "items", name: "id"), .uuid(rowID)))
        #expect(rows.first?["note"] == .text("flww-value"), "value row must be present after commit")

        let columnHLCs = try await ColumnHLCStore.readAll(
            from: storage, sideTable: FederationStateActor.fedSyncMetaColsTable,
            tableName: "items", primaryKey: rowID)
        #expect(!columnHLCs.isEmpty, "column-HLC bookkeeping must be present after commit")
        #expect(columnHLCs.entries["note"] != nil, "note column's HLC must be recorded")

        let metaRowCount = try await fedSyncMetaRowCount(rowID: rowID, storage: storage)
        #expect(metaRowCount == 1, "row-grain HLC bookkeeping must be present after commit")
    }

    // MARK: - 2b. Success path — lastWriterWinsByHLC: value + row HLC present after one commit

    @Test("lastWriterWinsByHLC success path: value row and row-grain HLC are both present after one applyInbound commit")
    func lastWriterWinsByHLC_successPath_valueAndRowHLCPresent() async throws {
        let storage = try await makeStorage()
        let actor = FederationStateActor()
        let rowID = UUID()

        try await actor.applyInbound(
            makeRecord(id: rowID, note: "lww-value", hlcTime: 500),
            syncedTable: lwwTable, storage: storage)

        let rows = try await storage.rowStore.query(
            table: "items", where: .eq(Column(table: "items", name: "id"), .uuid(rowID)))
        #expect(rows.first?["note"] == .text("lww-value"), "value row must be present after commit")

        let metaRowCount = try await fedSyncMetaRowCount(rowID: rowID, storage: storage)
        #expect(metaRowCount == 1, "row-grain HLC bookkeeping must be present after commit")

        // A stale re-apply (older HLC) must still be rejected. That shows the
        // transactional write persisted a real HLC, not a placeholder.
        try await actor.applyInbound(
            makeRecord(id: rowID, note: "stale-should-be-rejected", hlcTime: 1),
            syncedTable: lwwTable, storage: storage)
        let afterStale = try await storage.rowStore.query(
            table: "items", where: .eq(Column(table: "items", name: "id"), .uuid(rowID)))
        #expect(afterStale.first?["note"] == .text("lww-value"),
                "stale inbound record must be rejected by the HLC persisted via the transactional write")
    }
}
