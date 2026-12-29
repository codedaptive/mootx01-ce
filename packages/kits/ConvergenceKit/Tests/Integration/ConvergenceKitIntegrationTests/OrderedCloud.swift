// OrderedCloud.swift: a CloudKit database fake whose zone fetch returns its records in the given order, so one pull applies them in that order; every other call goes to a CloudZoneFake.
import CloudKit
@testable import ConvergenceKitCloudKit
@testable import ConvergenceKitCloudKitTestSupport

struct OrderedCloud: CloudKitDatabaseProtocol {
    let records: [CKRecord]
    let cloud = CloudZoneFake()

    func fetchZoneChanges(inZoneWith zoneID: CKRecordZone.ID, since token: CKServerChangeToken?) async throws -> CloudKitZoneChanges {
        CloudKitZoneChanges(modifiedRecords: records, deletedRecordIDs: [], changeToken: nil)
    }
    func fetch(withRecordIDs ids: [CKRecord.ID]) async throws -> [CKRecord.ID: Result<CKRecord, any Error>] {
        try await cloud.fetch(withRecordIDs: ids)
    }
    func modifyRecords(saving records: [CKRecord], deleting ids: [CKRecord.ID],
                       savePolicy: CKModifyRecordsOperation.RecordSavePolicy, atomically: Bool) async throws
        -> (saveResults: [CKRecord.ID: Result<CKRecord, any Error>], deleteResults: [CKRecord.ID: Result<Void, any Error>]) {
        try await cloud.modifyRecords(saving: records, deleting: ids, savePolicy: savePolicy, atomically: atomically)
    }
    func modifyRecordZones(saving zones: [CKRecordZone], deleting ids: [CKRecordZone.ID]) async throws
        -> (saveResults: [CKRecordZone.ID: Result<CKRecordZone, any Error>], deleteResults: [CKRecordZone.ID: Result<Void, any Error>]) {
        try await cloud.modifyRecordZones(saving: zones, deleting: ids)
    }
    func modifySubscriptions(saving subscriptions: [CKSubscription], deleting ids: [CKSubscription.ID]) async throws
        -> (saveResults: [CKSubscription.ID: Result<CKSubscription, any Error>], deleteResults: [CKSubscription.ID: Result<Void, any Error>]) {
        try await cloud.modifySubscriptions(saving: subscriptions, deleting: ids)
    }
}

