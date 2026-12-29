// An append-only insert gates a later delete in the same CloudKit pull.
import CloudKit
import Foundation
import Testing
import ConvergenceKit
@testable import ConvergenceKitCloudKit
@testable import ConvergenceKitCloudKitTestSupport
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes

@Suite struct CloudKitAppendOnlyInsertThenDeleteTests {
    @Test(arguments: [(Int64(1000), true, Int64(2000), Int64(0)), (3000, false, 3000, 1)])
    func insertThenDeleteInOnePull(testCase: (deleteTime: Int64, present: Bool, stamp: Int64, deleted: Int64)) async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.open(schema: SchemaDeclaration(kitID: "TestKit", version: 1, tables: [
            TableDeclaration(name: "items", columns: [.uuid("id"), .text("note")], primaryKey: ["id"])
        ]))
        let rowID = UUID()
        let zone = CKRecordZone.ID(zoneName: "BATCH-GATE", ownerName: CKCurrentUserDefaultName)
        let insertHLC = HLC(physicalTime: 2000, logicalCount: 0, nodeID: 1)
        let deleteHLC = HLC(physicalTime: testCase.deleteTime, logicalCount: 0, nodeID: 1)
        let insert = try CKRecordMapping.record(from: ["id": .uuid(rowID), "note": .text("inserted")],
            table: "items", rowKey: rowID, hlc: insertHLC, schemaVersion: 1, kitID: "TestKit", zone: zone,
            columnHLCs: ColumnHLCMap.stampAll(keys: ["note"], hlc: PackedHLC(insertHLC)), tableScopedRecordIDs: true)
        let tombstone = CKRecordMapping.tombstoneRecord(rowKey: rowID, table: "items", kitID: "TestKit",
            deleteHLC: deleteHLC, schemaVersion: 1, zone: zone, tableScopedRecordIDs: false)
        let engine = CloudKitSyncEngine(containerIdentifier: nil)
        await engine.stateActor.setTestDatabase(OrderedCloud(records: [insert, tombstone]))
        try await engine.enable(manifest: SyncManifest(kitID: "TestKit", schemaVersion: 1, zoneIdentifier: "BATCH-GATE",
            tables: [SyncedTable(name: "items", primaryKeyColumn: "id", conflictPolicy: .appendOnly, allowsTombstones: true)]), storage: storage)
        #expect(try await storage.rowStore.query(table: "_ck_sync_meta", where: nil).isEmpty)
        let receipt = try await engine.pull()
        #expect(receipt.pulled == 2)
        #expect(receipt.conflicts == 0)
        let row = try await storage.rowStore.query(table: "items", where: .eq(Column(table: "items", name: "id"), .uuid(rowID))).first
        #expect((row != nil) == testCase.present)
        let meta = try #require(try await storage.rowStore.query(table: "_ck_sync_meta", where: .and([
            .eq(Column(table: "_ck_sync_meta", name: "table_name"), .text("items")),
            .eq(Column(table: "_ck_sync_meta", name: "primary_key"), .text(rowID.uuidString))
        ])).first)
        #expect(meta["sync_hlc_wire"] == .blob(Data(HLC(physicalTime: testCase.stamp, logicalCount: 0, nodeID: 1).wireBytes)))
        #expect(meta["is_deleted"] == .int(testCase.deleted))
    }
}
