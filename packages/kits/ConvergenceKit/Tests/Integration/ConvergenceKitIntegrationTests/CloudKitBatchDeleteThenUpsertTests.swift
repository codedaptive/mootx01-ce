// A single CloudKit pull applies a tombstone before an upsert for the same row.
// The upsert must gate on the tombstone just written, not the pre-batch map.

import CloudKit
import Foundation
import Testing
import ConvergenceKit
@testable import ConvergenceKitCloudKit
@testable import ConvergenceKitCloudKitTestSupport
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes

@Suite struct CloudKitBatchDeleteThenUpsertTests {
    @Test(arguments: [
        (ConflictPolicy.lastWriterWinsByHLC, Int64?.none, Int64(1000), false),
        (.lastWriterWinsByHLC, nil, 2000, true), (.lastWriterWinsByHLC, nil, 3000, true),
        (.appendOnly, nil, 1000, false), (.appendOnly, nil, 2000, false), (.appendOnly, nil, 3000, true),
        (.fieldLevelLWW, nil, 1000, false), (.fieldLevelLWW, nil, 2000, true), (.fieldLevelLWW, nil, 3000, true),
        (.lastWriterWinsByHLC, 500, 1000, false), (.appendOnly, 500, 1000, false),
    ])
    func deleteThenUpsert(testCase: (policy: ConflictPolicy, preStamp: Int64?, upsertTime: Int64, present: Bool)) async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.open(schema: SchemaDeclaration(kitID: "TestKit", version: 1, tables: [
            TableDeclaration(name: "items", columns: [.uuid("id"), .text("note")], primaryKey: ["id"])
        ]))
        let rowID = UUID()
        _ = try await storage.rowStore.upsert(table: "items", values: ["id": .uuid(rowID), "note": .text("before")], conflictColumns: ["id"])
        let zone = CKRecordZone.ID(zoneName: "BATCH-GATE", ownerName: CKCurrentUserDefaultName)
        let deleteHLC = HLC(physicalTime: 2000, logicalCount: 0, nodeID: 1)
        let upsertHLC = HLC(physicalTime: testCase.upsertTime, logicalCount: 0, nodeID: 1)
        let tombstone = CKRecordMapping.tombstoneRecord(rowKey: rowID, table: "items", kitID: "TestKit",
            deleteHLC: deleteHLC, schemaVersion: 1, zone: zone, tableScopedRecordIDs: false)
        let upsert = try CKRecordMapping.record(from: ["id": .uuid(rowID), "note": .text("revived")],
            table: "items", rowKey: rowID, hlc: upsertHLC, schemaVersion: 1, kitID: "TestKit", zone: zone,
            columnHLCs: ColumnHLCMap.stampAll(keys: ["note"], hlc: PackedHLC(upsertHLC)), tableScopedRecordIDs: true)
        let engine = CloudKitSyncEngine(containerIdentifier: nil)
        await engine.stateActor.setTestDatabase(OrderedCloud(records: [tombstone, upsert]))
        try await engine.enable(manifest: SyncManifest(kitID: "TestKit", schemaVersion: 1, zoneIdentifier: "BATCH-GATE",
            tables: [SyncedTable(name: "items", primaryKeyColumn: "id", conflictPolicy: testCase.policy, allowsTombstones: true)]), storage: storage)
        if let preStamp = testCase.preStamp {
            _ = try await storage.rowStore.upsert(table: "_ck_sync_meta", values: [
                "table_name": .text("items"), "primary_key": .text(rowID.uuidString),
                "sync_hlc_wire": .blob(Data(HLC(physicalTime: preStamp, logicalCount: 0, nodeID: 1).wireBytes)),
                "schema_version": .int(1), "kit_id": .text("TestKit"), "is_deleted": .int(0),
            ], conflictColumns: ["table_name", "primary_key"])
        } else {
            #expect(try await storage.rowStore.query(table: "_ck_sync_meta", where: nil).isEmpty)
        }
        let receipt = try await engine.pull()
        #expect(receipt.pulled == 2)
        #expect(receipt.conflicts == 0)
        let row = try await storage.rowStore.query(table: "items", where: nil).first
        #expect((row != nil) == testCase.present)
        if testCase.present { #expect(row?["note"] == .text("revived")) }
        if testCase.upsertTime == 1000 {
            let meta = try #require(try await storage.rowStore.query(table: "_ck_sync_meta", where: nil).first)
            #expect(meta["is_deleted"] == .int(1))
            #expect(meta["sync_hlc_wire"] == .blob(Data(deleteHLC.wireBytes)))
        }
    }

    // Duplicate scoped IDs pin the loop's per-row keying, not a production CloudKit fetch.
    @Test(arguments: [ConflictPolicy.lastWriterWinsByHLC, .appendOnly, .fieldLevelLWW])
    func upsertDeleteStaleUpsert(policy: ConflictPolicy) async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.open(schema: SchemaDeclaration(kitID: "TestKit", version: 1, tables: [
            TableDeclaration(name: "items", columns: [.uuid("id"), .text("note")], primaryKey: ["id"])
        ]))
        let rowID = UUID()
        _ = try await storage.rowStore.upsert(table: "items", values: ["id": .uuid(rowID), "note": .text("before")], conflictColumns: ["id"])
        let zone = CKRecordZone.ID(zoneName: "BATCH-GATE", ownerName: CKCurrentUserDefaultName)
        let firstHLC = HLC(physicalTime: 1500, logicalCount: 0, nodeID: 1)
        let deleteHLC = HLC(physicalTime: 2000, logicalCount: 0, nodeID: 1)
        let staleHLC = HLC(physicalTime: 1000, logicalCount: 0, nodeID: 1)
        let first = try CKRecordMapping.record(from: ["id": .uuid(rowID), "note": .text("first")],
            table: "items", rowKey: rowID, hlc: firstHLC, schemaVersion: 1, kitID: "TestKit", zone: zone,
            columnHLCs: ColumnHLCMap.stampAll(keys: ["note"], hlc: PackedHLC(firstHLC)), tableScopedRecordIDs: true)
        let tombstone = CKRecordMapping.tombstoneRecord(rowKey: rowID, table: "items", kitID: "TestKit",
            deleteHLC: deleteHLC, schemaVersion: 1, zone: zone, tableScopedRecordIDs: false)
        let stale = try CKRecordMapping.record(from: ["id": .uuid(rowID), "note": .text("stale")],
            table: "items", rowKey: rowID, hlc: staleHLC, schemaVersion: 1, kitID: "TestKit", zone: zone,
            columnHLCs: ColumnHLCMap.stampAll(keys: ["note"], hlc: PackedHLC(staleHLC)), tableScopedRecordIDs: true)
        let engine = CloudKitSyncEngine(containerIdentifier: nil)
        await engine.stateActor.setTestDatabase(OrderedCloud(records: [first, tombstone, stale]))
        try await engine.enable(manifest: SyncManifest(kitID: "TestKit", schemaVersion: 1, zoneIdentifier: "BATCH-GATE",
            tables: [SyncedTable(name: "items", primaryKeyColumn: "id", conflictPolicy: policy, allowsTombstones: true)]), storage: storage)
        #expect(try await storage.rowStore.query(table: "_ck_sync_meta", where: nil).isEmpty)
        let receipt = try await engine.pull()
        #expect(receipt.pulled == 3)
        #expect(receipt.conflicts == 0)
        let rows = try await storage.rowStore.query(table: "items", where: nil)
        #expect(rows.isEmpty)
        let meta = try #require(try await storage.rowStore.query(table: "_ck_sync_meta", where: nil).first)
        #expect(meta["is_deleted"] == .int(1))
        #expect(meta["sync_hlc_wire"] == .blob(Data(deleteHLC.wireBytes)))
    }
}
