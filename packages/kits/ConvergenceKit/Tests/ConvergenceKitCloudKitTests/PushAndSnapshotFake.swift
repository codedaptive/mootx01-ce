// PushAndSnapshotFake.swift
//
// Stateful CloudKitDatabaseProtocol fake for the push-proof and readback tests.

import Testing
import Foundation
import CloudKit
@testable import ConvergenceKit
@testable import ConvergenceKitCloudKit
import SubstrateTypes


// MARK: - Push-proof fake (stateful, for tests (e) and (f))

/// Stateful in-memory fake that both records fetched by snapshot and accepts pushes.
/// Suitable for tests (e) push-proof and (f) readback independence.
actor PushAndSnapshotFake: CloudKitDatabaseProtocol {
    private var store: [CKRecord.ID: CKRecord] = [:]

    // Test instrumentation: track how many times modifyRecords was called and
    // with what batches, for duplicate-effect assertions in idempotent retry tests.
    private(set) var modifyCallCount = 0
    private(set) var lastSavedIDs: [CKRecord.ID] = []

    /// Seed a record without going through modifyRecords.
    func seed(_ record: CKRecord) {
        store[record.recordID] = record
    }

    func fetchZoneChanges(
        inZoneWith zoneID: CKRecordZone.ID,
        since token: CKServerChangeToken?
    ) async throws -> CloudKitZoneChanges {
        let records = store.values.filter { $0.recordID.zoneID == zoneID }
        return CloudKitZoneChanges(
            modifiedRecords: Array(records),
            deletedRecordIDs: [],
            changeToken: nil,
            moreComing: false
        )
    }

    func modifyRecords(
        saving recordsToSave: [CKRecord],
        deleting recordIDsToDelete: [CKRecord.ID],
        savePolicy: CKModifyRecordsOperation.RecordSavePolicy,
        atomically: Bool
    ) async throws -> (
        saveResults: [CKRecord.ID: Result<CKRecord, any Error>],
        deleteResults: [CKRecord.ID: Result<Void, any Error>]
    ) {
        modifyCallCount += 1
        lastSavedIDs = recordsToSave.map(\.recordID)
        var saveResults: [CKRecord.ID: Result<CKRecord, any Error>] = [:]
        for record in recordsToSave {
            store[record.recordID] = record
            saveResults[record.recordID] = .success(record)
        }
        var deleteResults: [CKRecord.ID: Result<Void, any Error>] = [:]
        for id in recordIDsToDelete {
            store.removeValue(forKey: id)
            deleteResults[id] = .success(())
        }
        return (saveResults, deleteResults)
    }

    func fetch(withRecordIDs recordIDs: [CKRecord.ID]) async throws -> [CKRecord.ID: Result<CKRecord, any Error>] {
        var results: [CKRecord.ID: Result<CKRecord, any Error>] = [:]
        for id in recordIDs {
            if let record = store[id] {
                results[id] = .success(record)
            } else {
                results[id] = .failure(NSError(domain: CKErrorDomain, code: CKError.Code.unknownItem.rawValue))
            }
        }
        return results
    }

    func modifyRecordZones(saving: [CKRecordZone], deleting: [CKRecordZone.ID]) async throws
    -> (saveResults: [CKRecordZone.ID: Result<CKRecordZone, any Error>], deleteResults: [CKRecordZone.ID: Result<Void, any Error>]) { ([:], [:]) }

    func modifySubscriptions(saving: [CKSubscription], deleting: [CKSubscription.ID]) async throws
    -> (saveResults: [CKSubscription.ID: Result<CKSubscription, any Error>], deleteResults: [CKSubscription.ID: Result<Void, any Error>]) { ([:], [:]) }
}
