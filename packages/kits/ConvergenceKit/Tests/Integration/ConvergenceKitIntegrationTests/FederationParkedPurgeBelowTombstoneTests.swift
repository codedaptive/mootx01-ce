// A delete below a local tombstone purges only older parked CloudKit outbox entries.
import Foundation
import Testing
import ConvergenceKit
@testable import ConvergenceKitFederation
@testable import ConvergenceKitCloudKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes

@Suite struct FederationParkedPurgeBelowTombstoneTests {
    @Test("delete below local tombstone purges only older parked outbox entries",
          arguments: [(time: Int64(500), kept: false), (time: Int64(1500), kept: true)])
    func deleteBelowLocalTombstonePurgesOnlyOlderParkedOutboxEntries(
        testCase: (time: Int64, kept: Bool)
    ) async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.open(schema: SchemaDeclaration(kitID: "TestKit", version: 1, tables: [
            TableDeclaration(name: "items", columns: [.uuid("id"), .text("note"), .bitmap("flags")], primaryKey: ["id"])
        ]))
        try await FederationStateActor.ensureFedSyncMetaTable(storage: storage)
        try await CKSideSchema.ensure(storage: storage)
        let rowID = UUID()
        _ = try await storage.rowStore.upsert(
            table: "items", values: ["id": .uuid(rowID), "note": .text("still present"), "flags": .bitmap(0)],
            conflictColumns: ["id"])
        _ = try await storage.rowStore.upsert(table: "_fed_sync_meta", values: [
            "table_name": .text("items"), "primary_key": .text(rowID.uuidString),
            "sync_hlc_wire": .blob(Data(HLC(physicalTime: 2000, logicalCount: 0, nodeID: 1).wireBytes)),
            "schema_version": .int(1), "kit_id": .text("TestKit"), "is_deleted": .int(1),
        ], conflictColumns: ["table_name", "primary_key"])
        let entryID = UUID()
        let entry = OutboxEntry(
            id: entryID, tableName: "items", rowKey: rowID.uuidString, event: .update,
            valuesData: nil,
            hlcWireBytes: Data(HLC(physicalTime: testCase.time, logicalCount: 0, nodeID: 1).wireBytes),
            enqueuedAt: "2026-01-01T00:00:00Z", retryCount: 3, isParked: true)
        try await OutboxStore.append(entry: entry, to: storage)
        try await OutboxStore.park(id: entryID, from: storage)
        let seeded = try await OutboxStore.parkedEntries(from: storage)
        try #require(seeded.contains { $0.id == entryID })

        let delete = SyncRecord(
            table: "items", event: .delete, rowKey: rowID, values: nil,
            hlc: PackedHLC(HLC(physicalTime: 1000, logicalCount: 0, nodeID: 1)),
            schemaVersion: 1, kitID: "TestKit")
        let syncedTable = SyncedTable(name: "items", primaryKeyColumn: "id", conflictPolicy: .lastWriterWinsByHLC)
        try await FederationStateActor().applyInbound(delete, syncedTable: syncedTable, storage: storage)

        let parked = try await OutboxStore.parkedEntries(from: storage)
        #expect(parked.contains { $0.id == entryID } == testCase.kept)
    }
}
