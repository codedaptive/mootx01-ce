// An append-only insert gates a later delete in the same Federation pull.
import Foundation
import Testing
import ConvergenceKit
import ConvergenceKitFederation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes

@Suite struct FederationAppendOnlyInsertThenDeleteTests {
    @Test(arguments: [(Int64(1000), true, Int64(2000), Int64(0)), (3000, false, 3000, 1)])
    func insertThenDeleteInOnePull(testCase: (deleteTime: Int64, present: Bool, stamp: Int64, deleted: Int64)) async throws {
        let source = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let target = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let schema = SchemaDeclaration(kitID: "TestKit", version: 1, tables: [
            TableDeclaration(name: "items", columns: [.uuid("id"), .text("note")], primaryKey: ["id"])
        ])
        try await source.open(schema: schema)
        try await target.open(schema: schema)
        let relay = FederationRelay()
        let sender = FederationSyncEngine(relay: relay), receiver = FederationSyncEngine(relay: relay)
        let manifest = SyncManifest(kitID: "TestKit", schemaVersion: 1, zoneIdentifier: "BATCH-GATE", tables: [
            SyncedTable(name: "items", primaryKeyColumn: "id", conflictPolicy: .appendOnly, allowsTombstones: true)
        ])
        try await sender.enable(manifest: manifest, storage: source)
        try await receiver.enable(manifest: manifest, storage: target)
        try await sender.pair(with: receiver, family: HyperplaneFamilySpec(seed: 7))
        // The first pull runs the daily tombstone sweep while there is nothing to
        // sweep, so the batch pull's old literal HLCs survive it.
        #expect(try await receiver.pull().pulled == 0)
        let rowID = UUID()
        let insertHLC = HLC(physicalTime: 2000, logicalCount: 0, nodeID: 1)
        let deleteHLC = HLC(physicalTime: testCase.deleteTime, logicalCount: 0, nodeID: 1)
        let records = [
            SyncRecord(table: "items", event: .insert, rowKey: rowID,
                values: SyncValueMap(["id": .uuid(rowID), "note": .text("inserted")]),
                hlc: PackedHLC(insertHLC), schemaVersion: 1, kitID: "TestKit"),
            SyncRecord(table: "items", event: .delete, rowKey: rowID, values: nil,
                hlc: PackedHLC(deleteHLC), schemaVersion: 1, kitID: "TestKit")
        ]
        for (record, hlc) in zip(records, [insertHLC, deleteHLC]) {
            try await FedOutboxStore.append(entry: FedOutboxEntry(
                id: UUID(), tableName: "items", rowKey: rowID.uuidString,
                hlcWireBytes: Data(hlc.wireBytes), payload: try JSONEncoder().encode(record),
                enqueuedAt: "2026-01-01T00:00:00Z"
            ), to: source, table: FederationSyncEngine.outboxTable)
            #expect(try await sender.push().pushed == 1)
        }
        let receipt = try await receiver.pull()
        #expect(receipt.pulled == 2)
        #expect(receipt.conflicts == 0)
        let row = try await target.rowStore.query(table: "items", where: .eq(Column(table: "items", name: "id"), .uuid(rowID))).first
        #expect((row != nil) == testCase.present)
        let meta = try #require(try await target.rowStore.query(table: "_fed_sync_meta", where: .and([
            .eq(Column(table: "_fed_sync_meta", name: "table_name"), .text("items")),
            .eq(Column(table: "_fed_sync_meta", name: "primary_key"), .text(rowID.uuidString))
        ])).first)
        #expect(meta["sync_hlc_wire"] == .blob(Data(HLC(physicalTime: testCase.stamp, logicalCount: 0, nodeID: 1).wireBytes)))
        #expect(meta["is_deleted"] == .int(testCase.deleted))
        try await sender.disable()
        try await receiver.disable()
    }
}
