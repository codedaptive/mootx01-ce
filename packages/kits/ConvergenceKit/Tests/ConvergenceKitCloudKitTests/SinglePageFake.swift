// SinglePageFake.swift
//
// Single-page CloudKitDatabaseProtocol fake for the zone snapshot tests.

import Testing
import Foundation
import CloudKit
@testable import ConvergenceKit
@testable import ConvergenceKitCloudKit
import SubstrateTypes


/// Simple single-page fake — returns one batch, moreComing = false.
actor SinglePageFake: CloudKitDatabaseProtocol {
    private let records: [CKRecord]
    private(set) var fetchCallCount = 0

    init(records: [CKRecord]) {
        self.records = records
    }

    func fetchZoneChanges(
        inZoneWith zoneID: CKRecordZone.ID,
        since token: CKServerChangeToken?
    ) async throws -> CloudKitZoneChanges {
        fetchCallCount += 1
        return CloudKitZoneChanges(
            modifiedRecords: records,
            deletedRecordIDs: [],
            changeToken: nil,
            moreComing: false
        )
    }

    func modifyRecords(saving: [CKRecord], deleting: [CKRecord.ID],
                       savePolicy: CKModifyRecordsOperation.RecordSavePolicy,
                       atomically: Bool) async throws
    -> (saveResults: [CKRecord.ID: Result<CKRecord, any Error>],
        deleteResults: [CKRecord.ID: Result<Void, any Error>]) {
        // No-op: snapshot tests must never call this.
        throw ZoneSnapshotError.decodeFailure(
            recordName: "unexpected-modify",
            underlying: NSError(domain: "test", code: 99, userInfo: [NSLocalizedDescriptionKey: "modifyRecords must not be called by snapshot"])
        )
    }
    func fetch(withRecordIDs: [CKRecord.ID]) async throws -> [CKRecord.ID: Result<CKRecord, any Error>] { [:] }
    func modifyRecordZones(saving: [CKRecordZone], deleting: [CKRecordZone.ID]) async throws
    -> (saveResults: [CKRecordZone.ID: Result<CKRecordZone, any Error>], deleteResults: [CKRecordZone.ID: Result<Void, any Error>]) { ([:], [:]) }
    func modifySubscriptions(saving: [CKSubscription], deleting: [CKSubscription.ID]) async throws
    -> (saveResults: [CKSubscription.ID: Result<CKSubscription, any Error>], deleteResults: [CKSubscription.ID: Result<Void, any Error>]) { ([:], [:]) }
}
