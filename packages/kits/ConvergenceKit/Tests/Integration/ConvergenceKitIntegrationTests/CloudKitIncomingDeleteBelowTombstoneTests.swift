// CloudKit `.lastWriterWinsByHLC` incoming delete against a stored stamp: applies below a
// tombstone stamp, is dropped below a live stamp, and purges only older parked outbox entries.

import Foundation
import Testing
import ConvergenceKit
@testable import ConvergenceKitCloudKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes

@Suite struct CloudKitIncomingDeleteBelowTombstoneTests {
    private let syncedTable = SyncedTable(
        name: "items", primaryKeyColumn: "id", conflictPolicy: .lastWriterWinsByHLC)

    private func setup(isDeleted: Int64) async throws -> (any Storage, UUID, DecodedRecord) {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.open(schema: SchemaDeclaration(kitID: "TestKit", version: 1, tables: [
            TableDeclaration(name: "items", columns: [.uuid("id"), .text("note"), .bitmap("flags")], primaryKey: ["id"])
        ]))
        try await CKSideSchema.ensure(storage: storage)
        let rowID = UUID()
        _ = try await storage.rowStore.upsert(
            table: "items", values: ["id": .uuid(rowID), "note": .text("still present"), "flags": .bitmap(0)],
            conflictColumns: ["id"])
        _ = try await storage.rowStore.upsert(table: "_ck_sync_meta", values: [
            "table_name": .text("items"), "primary_key": .text(rowID.uuidString),
            "sync_hlc_wire": .blob(Data(HLC(physicalTime: 2000, logicalCount: 0, nodeID: 1).wireBytes)),
            "schema_version": .int(1), "kit_id": .text("TestKit"), "is_deleted": .int(isDeleted),
        ], conflictColumns: ["table_name", "primary_key"])
        var delete = DecodedRecord(
            table: "items", rowKey: rowID, values: [:],
            syncMeta: SyncMeta(hlc: HLC(physicalTime: 1000, logicalCount: 0, nodeID: 1),
                               schemaVersion: 1, kitID: "TestKit"))
        delete.isTombstone = true
        return (storage, rowID, delete)
    }

    @Test("incoming delete over local tombstone applies and keeps larger HLC", arguments: [false, true])
    func incomingDeleteOverLocalTombstone(preloaded: Bool) async throws {
        let (storage, rowID, delete) = try await setup(isDeleted: 1)
        let map: [String: HLC]? = preloaded
            ? ["items|\(rowID.uuidString)": HLC(physicalTime: 500, logicalCount: 0, nodeID: 1)] : nil
        try await CloudKitStateActor(containerIdentifier: nil).applyInbound(
            delete, syncedTable: syncedTable, storage: storage, preloadedSyncHLCs: map)

        let rows = try await storage.rowStore.query(table: "items", where: nil)
        #expect(rows.isEmpty)
        let meta = try #require(try await storage.rowStore.query(table: "_ck_sync_meta", where: nil).first)
        #expect(meta["sync_hlc_wire"] == .blob(Data(HLC(physicalTime: 2000, logicalCount: 0, nodeID: 1).wireBytes)))
        #expect(meta["is_deleted"] == .int(1))
    }

    @Test("delete below local tombstone purges only older parked outbox entries",
          arguments: [(time: Int64(500), kept: false), (time: Int64(1000), kept: true),
                      (time: Int64(1500), kept: true)])
    func deleteBelowLocalTombstonePurgesOnlyOlderParkedOutboxEntries(
        testCase: (time: Int64, kept: Bool)
    ) async throws {
        let (storage, rowID, delete) = try await setup(isDeleted: 1)
        let entryID = UUID()
        let entry = OutboxEntry(
            id: entryID, tableName: "items", rowKey: rowID.uuidString, event: .update,
            valuesData: nil, hlcWireBytes: Data(HLC(physicalTime: testCase.time, logicalCount: 0, nodeID: 1).wireBytes),
            enqueuedAt: "2026-01-01T00:00:00Z", retryCount: 3, isParked: true)
        try await OutboxStore.append(entry: entry, to: storage)
        try await OutboxStore.park(id: entryID, from: storage)
        try #require(try await OutboxStore.parkedEntries(from: storage).contains { $0.id == entryID })

        try await CloudKitStateActor(containerIdentifier: nil).applyInbound(
            delete, syncedTable: syncedTable, storage: storage)
        let parked = try await OutboxStore.parkedEntries(from: storage)
        #expect(parked.contains { $0.id == entryID } == testCase.kept)
    }

    @Test("delete below a live stamp raised earlier in the batch is dropped")
    func deleteBelowLiveStampRaisedEarlierInBatch() async throws {
        let (storage, rowID, delete) = try await setup(isDeleted: 0)
        let map = ["items|\(rowID.uuidString)": HLC(physicalTime: 500, logicalCount: 0, nodeID: 1)]
        try await CloudKitStateActor(containerIdentifier: nil).applyInbound(
            delete, syncedTable: syncedTable, storage: storage, preloadedSyncHLCs: map)

        let rows = try await storage.rowStore.query(table: "items", where: nil)
        #expect(rows.count == 1)
        let meta = try #require(try await storage.rowStore.query(table: "_ck_sync_meta", where: nil).first)
        #expect(meta["sync_hlc_wire"] == .blob(Data(HLC(physicalTime: 2000, logicalCount: 0, nodeID: 1).wireBytes)))
        #expect(meta["is_deleted"] == .int(0))
    }
}
