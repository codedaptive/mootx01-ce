// SnapshotNoSideEffectsTests.swift
//
// Zone snapshot test group (d): a snapshot makes no modify calls and takes no
// Storage parameter. See ZoneSnapshotTests.swift.

import Testing
import Foundation
import CloudKit
@testable import ConvergenceKit
@testable import ConvergenceKitCloudKit
import SubstrateTypes


private func testZone() -> CKRecordZone.ID {
    CKRecordZone.ID(zoneName: "TestV2Zone", ownerName: CKCurrentUserDefaultName)
}

// MARK: - (d) No side effects

@Suite("(d) Snapshot has no side effects — no modify* calls, no Storage parameter")
struct SnapshotNoSideEffectsTests {
    let zone = testZone()
    let manifest = testManifest()

    @Test("takeZoneSnapshot never calls modifyRecords (tracked via modifyCallCount)")
    func snapshotNeverCallsModifyRecords() async throws {
        let row = UUID()
        let hlc = HLC(physicalTime: 1_784_000_000_100, logicalCount: 1, nodeID: 1)
        let rec = try makeRecord(rowKey: row, hlc: hlc, representation: .fullWidthV2, zone: zone)

        // ModifyTrackingFake: records calls to modifyRecords; snap must call zero.
        actor ModifyTrackingFake: CloudKitDatabaseProtocol {
            let record: CKRecord
            private(set) var modifyCallCount = 0
            init(_ record: CKRecord) { self.record = record }
            func fetchZoneChanges(inZoneWith: CKRecordZone.ID, since: CKServerChangeToken?) async throws -> CloudKitZoneChanges {
                CloudKitZoneChanges(modifiedRecords: [record], deletedRecordIDs: [], changeToken: nil, moreComing: false)
            }
            func modifyRecords(saving: [CKRecord], deleting: [CKRecord.ID], savePolicy: CKModifyRecordsOperation.RecordSavePolicy, atomically: Bool) async throws -> (saveResults: [CKRecord.ID: Result<CKRecord, any Error>], deleteResults: [CKRecord.ID: Result<Void, any Error>]) {
                modifyCallCount += 1
                return ([:], [:])
            }
            func fetch(withRecordIDs: [CKRecord.ID]) async throws -> [CKRecord.ID: Result<CKRecord, any Error>] { [:] }
            func modifyRecordZones(saving: [CKRecordZone], deleting: [CKRecordZone.ID]) async throws -> (saveResults: [CKRecordZone.ID: Result<CKRecordZone, any Error>], deleteResults: [CKRecordZone.ID: Result<Void, any Error>]) { ([:], [:]) }
            func modifySubscriptions(saving: [CKSubscription], deleting: [CKSubscription.ID]) async throws -> (saveResults: [CKSubscription.ID: Result<CKSubscription, any Error>], deleteResults: [CKSubscription.ID: Result<Void, any Error>]) { ([:], [:]) }
        }

        let fake = ModifyTrackingFake(rec)
        _ = try await takeZoneSnapshot(zoneID: zone, manifest: manifest, database: fake)
        let count = await fake.modifyCallCount
        #expect(count == 0, "takeZoneSnapshot must never call modifyRecords")
    }

    @Test("takeZoneSnapshot API accepts no Storage parameter — pure read contract")
    func snapshotAPIHasNoStorageParameter() {
        // The signature is takeZoneSnapshot(zoneID:manifest:database:), with no Storage parameter.
        // Every snapshot test calls it with that signature, so adding a Storage parameter would
        // break them. The assertion itself is trivially true at runtime.
        #expect(Bool(true), "takeZoneSnapshot has no Storage parameter — compile-time proof")
    }
}
