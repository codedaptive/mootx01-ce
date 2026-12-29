// PartialFailFake.swift
//
// Partial-failure CloudKitDatabaseProtocol fake for the push-proof tests.

import Testing
import Foundation
import CloudKit
@testable import ConvergenceKit
@testable import ConvergenceKitCloudKit
import SubstrateTypes


/// Partial-failure fake: fails the first `failCount` save records, succeeds the rest.
actor PartialFailFake: CloudKitDatabaseProtocol {
    private var store: [CKRecord.ID: CKRecord] = [:]
    let failCount: Int
    private(set) var modifyCallCount = 0

    init(failCount: Int) { self.failCount = failCount }

    func seed(_ record: CKRecord) { store[record.recordID] = record }

    func fetchZoneChanges(inZoneWith zoneID: CKRecordZone.ID, since token: CKServerChangeToken?) async throws -> CloudKitZoneChanges {
        let records = store.values.filter { $0.recordID.zoneID == zoneID }
        return CloudKitZoneChanges(modifiedRecords: Array(records), deletedRecordIDs: [], changeToken: nil, moreComing: false)
    }

    func modifyRecords(
        saving recordsToSave: [CKRecord],
        deleting recordIDsToDelete: [CKRecord.ID],
        savePolicy: CKModifyRecordsOperation.RecordSavePolicy,
        atomically: Bool
    ) async throws -> (saveResults: [CKRecord.ID: Result<CKRecord, any Error>], deleteResults: [CKRecord.ID: Result<Void, any Error>]) {
        modifyCallCount += 1
        let perRecordError = NSError(domain: CKErrorDomain, code: CKError.Code.networkUnavailable.rawValue)
        var saveResults: [CKRecord.ID: Result<CKRecord, any Error>] = [:]
        var failIdx = 0
        for record in recordsToSave {
            if failIdx < failCount {
                saveResults[record.recordID] = .failure(perRecordError)
                failIdx += 1
            } else {
                store[record.recordID] = record
                saveResults[record.recordID] = .success(record)
            }
        }
        var deleteResults: [CKRecord.ID: Result<Void, any Error>] = [:]
        for id in recordIDsToDelete {
            store.removeValue(forKey: id)
            deleteResults[id] = .success(())
        }
        return (saveResults, deleteResults)
    }

    func fetch(withRecordIDs: [CKRecord.ID]) async throws -> [CKRecord.ID: Result<CKRecord, any Error>] { [:] }
    func modifyRecordZones(saving: [CKRecordZone], deleting: [CKRecordZone.ID]) async throws -> (saveResults: [CKRecordZone.ID: Result<CKRecordZone, any Error>], deleteResults: [CKRecordZone.ID: Result<Void, any Error>]) { ([:], [:]) }
    func modifySubscriptions(saving: [CKSubscription], deleting: [CKSubscription.ID]) async throws -> (saveResults: [CKSubscription.ID: Result<CKSubscription, any Error>], deleteResults: [CKSubscription.ID: Result<Void, any Error>]) { ([:], [:]) }
}
