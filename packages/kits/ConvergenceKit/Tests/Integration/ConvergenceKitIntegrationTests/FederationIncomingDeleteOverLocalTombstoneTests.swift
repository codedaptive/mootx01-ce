// FederationIncomingDeleteOverLocalTombstoneTests.swift
//
// A delete older than a stored tombstone HLC still removes a row that is
// present, and the larger tombstone HLC is kept.
//
// The test drives FederationStateActor.applyInbound directly (via @testable
// import) against InMemoryStorage, so HLC values are fully controlled.

import Testing
import Foundation
@testable import ConvergenceKitFederation
import ConvergenceKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory

@Suite("Federation incoming delete over a local tombstone")
struct FederationIncomingDeleteOverLocalTombstoneTests {

    // MARK: - Helpers

    /// Opens InMemory storage with an `items` table and the `_fed_sync_meta` side
    /// table, where applyInbound reads and writes the HLC for each row.
    ///
    /// The test calls `applyInbound` directly, bypassing `enable()`, so the
    /// side table must be created here.
    func makeStorage() async throws -> any Storage {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .inMemory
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
        // Ensure _fed_sync_meta exists so applyInbound can read and write HLCs
        // from the side table, not from the row. enable() calls this on the production path.
        try await FederationStateActor.ensureFedSyncMetaTable(storage: storage)
        return storage
    }

    let syncedTable = SyncedTable(
        name: "items",
        primaryKeyColumn: "id",
        conflictPolicy: .lastWriterWinsByHLC
    )

    /// Build a SyncRecord for a delete with explicit HLC physical time.
    func makeDeleteRecord(id: UUID, hlcTime: Int64) -> SyncRecord {
        let hlc = HLC(physicalTime: hlcTime, logicalCount: 0, nodeID: 1)
        return SyncRecord(
            table: "items",
            event: .delete,
            rowKey: id,
            values: nil,
            hlc: PackedHLC(hlc),
            schemaVersion: 1,
            kitID: "TestKit"
        )
    }

    func seedLocalTombstoneWithRow(storage: any Storage, rowID: UUID) async throws {
        _ = try await storage.rowStore.upsert(
            table: "items",
            values: ["id": .uuid(rowID), "note": .text("still present"), "flags": .bitmap(0)],
            conflictColumns: ["id"]
        )
        _ = try await storage.rowStore.upsert(
            table: "_fed_sync_meta",
            values: [
                "table_name": .text("items"),
                "primary_key": .text(rowID.uuidString),
                "sync_hlc_wire": .blob(Data(HLC(physicalTime: 2000, logicalCount: 0, nodeID: 1).wireBytes)),
                "schema_version": .int(1),
                "kit_id": .text("TestKit"),
                "is_deleted": .int(1),
            ],
            conflictColumns: ["table_name", "primary_key"]
        )
    }

    @Test("incoming delete over local tombstone applies and keeps larger HLC")
    func incomingDeleteOverLocalTombstoneAppliesAndKeepsLargerHLC() async throws {
        let storage = try await makeStorage()
        let rowID = UUID()
        try await seedLocalTombstoneWithRow(storage: storage, rowID: rowID)

        try await FederationStateActor().applyInbound(
            makeDeleteRecord(id: rowID, hlcTime: 1000), syncedTable: syncedTable, storage: storage)

        let rows = try await storage.rowStore.query(
            table: "items", where: .eq(Column(table: "items", name: "id"), .uuid(rowID)))
        #expect(rows.isEmpty, "incoming delete must remove the row")
        let metaRows = try await storage.rowStore.query(
            table: "_fed_sync_meta", where: .and([
                .eq(Column(table: "_fed_sync_meta", name: "table_name"), .text("items")),
                .eq(Column(table: "_fed_sync_meta", name: "primary_key"), .text(rowID.uuidString))
            ]))
        let meta = try #require(metaRows.first)
        #expect(meta["is_deleted"] == .int(1))
        guard case .blob(let wire) = meta["sync_hlc_wire"] else {
            Issue.record("tombstone HLC wire is missing")
            return
        }
        let hlc = try HLC(wireBytes: [UInt8](wire))
        #expect(hlc.physicalTime == 2000)
    }
}
