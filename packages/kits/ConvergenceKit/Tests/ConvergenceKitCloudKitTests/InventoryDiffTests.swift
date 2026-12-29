// InventoryDiffTests.swift
//
// Zone snapshot test group (b): the inventory diff between two snapshots
// detects added, tombstoned and deleted records. See ZoneSnapshotTests.swift.

import Testing
import Foundation
import CloudKit
@testable import ConvergenceKit
@testable import ConvergenceKitCloudKit
import SubstrateTypes


private func testZone() -> CKRecordZone.ID {
    CKRecordZone.ID(zoneName: "TestV2Zone", ownerName: CKCurrentUserDefaultName)
}

// MARK: - (b) Inventory diff

@Suite("(b) Inventory diff between two snapshots detects changed records")
struct InventoryDiffTests {
    let zone = testZone()
    let manifest = testManifest()

    @Test("second snapshot after adding a record shows the new record")
    func addedRecordDetected() async throws {
        let rowA = UUID()
        let rowB = UUID()
        let hlcA = HLC(physicalTime: 1_784_000_000_100, logicalCount: 1, nodeID: 1)
        let hlcB = HLC(physicalTime: 1_784_000_000_200, logicalCount: 1, nodeID: 1)
        let recA = try makeRecord(rowKey: rowA, hlc: hlcA, representation: .fullWidthV2, zone: zone)
        let recB = try makeRecord(rowKey: rowB, hlc: hlcB, representation: .fullWidthV2, zone: zone)

        // First snapshot: only recA.
        let fake1 = SinglePageFake(records: [recA])
        let snap1 = try await takeZoneSnapshot(zoneID: zone, manifest: manifest, database: fake1)

        // Second snapshot: recA + recB.
        let fake2 = SinglePageFake(records: [recA, recB])
        let snap2 = try await takeZoneSnapshot(zoneID: zone, manifest: manifest, database: fake2)

        let added = snap2.inventory.subtracting(snap1.inventory)
        #expect(added.count == 1)
        #expect(added.first?.recordName == rowB.uuidString, "new record must appear in inventory diff")
    }

    @Test("second snapshot after tombstoning a record removes it from inventory")
    func tombstonedRecordRemovedFromInventory() async throws {
        let rowA = UUID()
        let hlcA = HLC(physicalTime: 1_784_000_000_100, logicalCount: 1, nodeID: 1)
        let hlcDel = HLC(physicalTime: 1_784_000_000_200, logicalCount: 1, nodeID: 1)
        let recA = try makeRecord(rowKey: rowA, hlc: hlcA, representation: .fullWidthV2, zone: zone)
        // Build a typed tombstone CKRecord for rowA.
        let tombstone = CKRecordMapping.tombstoneRecord(
            rowKey: rowA,
            table: "items",
            kitID: "snap_test",
            deleteHLC: hlcDel,
            schemaVersion: 1,
            zone: zone,
            representation: .fullWidthV2
        )

        let fake1 = SinglePageFake(records: [recA])
        let snap1 = try await takeZoneSnapshot(zoneID: zone, manifest: manifest, database: fake1)
        #expect(snap1.inventory.count == 1)

        // Second snapshot: only the tombstone (the live record is gone, tombstone is returned).
        let fake2 = SinglePageFake(records: [tombstone])
        let snap2 = try await takeZoneSnapshot(zoneID: zone, manifest: manifest, database: fake2)

        let removed = snap1.inventory.subtracting(snap2.inventory)
        #expect(removed.count == 1, "tombstoned record must disappear from second snapshot")
        #expect(snap2.inventory.isEmpty, "second snapshot must have empty live inventory after tombstone")
    }

    @Test("raw record-ID deletion removes the record from inventory")
    func rawIDDeletionRemovedFromInventory() async throws {
        let rowA = UUID()
        let hlcA = HLC(physicalTime: 1_784_000_000_100, logicalCount: 1, nodeID: 1)
        let recA = try makeRecord(rowKey: rowA, hlc: hlcA, representation: .fullWidthV2, zone: zone)
        let deletedID = CKRecord.ID(recordName: rowA.uuidString, zoneID: zone)

        // Fake returns both the record and its deletion (simulates a zone where the
        // record was inserted and then deleted — the change set carries both).
        // The snapshot must apply them in order: insert then delete → empty inventory.
        // In this fake we return modifiedRecords=[recA] and deletedRecordIDs=[deletedID].
        final class InsertThenDeleteFake: CloudKitDatabaseProtocol {
            let recA: CKRecord
            let deletedID: CKRecord.ID
            init(recA: CKRecord, deletedID: CKRecord.ID) {
                self.recA = recA
                self.deletedID = deletedID
            }
            func fetchZoneChanges(inZoneWith zoneID: CKRecordZone.ID, since token: CKServerChangeToken?) async throws -> CloudKitZoneChanges {
                return CloudKitZoneChanges(modifiedRecords: [recA], deletedRecordIDs: [deletedID], changeToken: nil, moreComing: false)
            }
            func modifyRecords(saving: [CKRecord], deleting: [CKRecord.ID], savePolicy: CKModifyRecordsOperation.RecordSavePolicy, atomically: Bool) async throws -> (saveResults: [CKRecord.ID: Result<CKRecord, any Error>], deleteResults: [CKRecord.ID: Result<Void, any Error>]) { ([:], [:]) }
            func fetch(withRecordIDs: [CKRecord.ID]) async throws -> [CKRecord.ID: Result<CKRecord, any Error>] { [:] }
            func modifyRecordZones(saving: [CKRecordZone], deleting: [CKRecordZone.ID]) async throws -> (saveResults: [CKRecordZone.ID: Result<CKRecordZone, any Error>], deleteResults: [CKRecordZone.ID: Result<Void, any Error>]) { ([:], [:]) }
            func modifySubscriptions(saving: [CKSubscription], deleting: [CKSubscription.ID]) async throws -> (saveResults: [CKSubscription.ID: Result<CKSubscription, any Error>], deleteResults: [CKSubscription.ID: Result<Void, any Error>]) { ([:], [:]) }
        }

        let fake = InsertThenDeleteFake(recA: recA, deletedID: deletedID)
        let snap = try await takeZoneSnapshot(zoneID: zone, manifest: manifest, database: fake)
        // Raw ID deletion removes the record from inventory; the snapshot sees an empty zone.
        #expect(snap.inventory.isEmpty, "raw-ID deleted record must be absent from inventory")
    }
}
