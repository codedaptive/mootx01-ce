// FakeCloudKitDatabase.swift
//
// The CAS-correct in-process CloudKit database fake used by the slot registry
// tests (SlotRegistryTests.swift, SlotClaimTests+TransportFailures.swift,
// EpochFenceTests.swift) and the Harness slot
// fencing scenarios. Over 150 lines: it is one fake implementing the whole
// CloudKitDatabaseProtocol, kept whole.

import Testing
import Foundation
import CloudKit
@testable import ConvergenceKitCloudKit
import ConvergenceKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes

// MARK: - FakeCloudKitDatabase

/// In-process CAS-correct CloudKit database for slot registry tests.
///
/// CAS semantics (ifServerRecordUnchanged):
/// - No existing record for the slot → insert succeeds.
/// - Existing record AND incoming record is the SAME object (mutation-in-place) → update succeeds.
/// - Existing record AND incoming record is a DIFFERENT object → CAS conflict → throws serverRecordChanged.
///
/// This faithfully models CloudKit's own behavior: a fetched CKRecord carries the server change tag
/// as an opaque property; saving the fetched-and-mutated instance passes the server's check because
/// the tag matches; saving a freshly-constructed instance fails because it has no change tag.
/// Object identity is a reliable in-process proxy for this.
///
/// modifyRecordZones is a no-op that always succeeds (not needed for registry tests).
/// fetchZoneChanges is a no-op (not used by SlotClaimOperation or EpochFence).
actor FakeCloudKitDatabase: CloudKitDatabaseProtocol {

    // The in-memory record store: ID → CKRecord
    private var store: [CKRecord.ID: CKRecord] = [:]

    // CAS check: the ObjectIdentifier of the record that was last stored for each ID.
    // A fresh CKRecord has a different ObjectIdentifier than any stored record.
    private var storedIdentifiers: [CKRecord.ID: ObjectIdentifier] = [:]

    /// One-shot per-record failure returned from the next save call.
    private var nextSaveFailureCode: CKError.Code?

    /// When true, the next save call omits the requested record from saveResults.
    private var omitNextSaveResult = false

    /// One-shot per-record failure returned from the next fetch call.
    private var nextFetchFailureCode: CKError.Code?

    /// When true, the next fetch call omits its first requested record.
    private var omitNextFetchResult = false

    /// Number of modifyRecords calls, used to prove a CAS loss caused a retry.
    private var modifyRecordsCallCount = 0

    /// Pre-populate the fake database with a record, bypassing CAS.
    /// Used by tests to set up initial registry state (occupied slots, ghosts, etc.).
    func seed(record: CKRecord) {
        store[record.recordID] = record
        storedIdentifiers[record.recordID] = ObjectIdentifier(record)
    }

    /// Overwrite a slot's epoch field, simulating eviction by another device
    /// while this device was away. Used by the fence-epoch-mismatch test.
    func bumpEpoch(for recordID: CKRecord.ID, to newEpoch: Int64) {
        guard let record = store[recordID] else { return }
        record["epoch"] = newEpoch as CKRecordValue
        // Keep same object identity — the record was modified server-side
    }

    /// Return a per-record failure, rather than throwing, for the next save.
    func failNextSaveResult(with code: CKError.Code) {
        nextSaveFailureCode = code
    }

    /// Omit the requested record from the next saveResults dictionary.
    func omitNextSaveResultOnce() {
        omitNextSaveResult = true
    }

    /// Return a per-record failure, rather than throwing, for the next fetch.
    func failNextFetchResult(with code: CKError.Code) {
        nextFetchFailureCode = code
    }

    /// Omit the first requested record from the next fetch result dictionary.
    func omitNextFetchResultOnce() {
        omitNextFetchResult = true
    }

    /// Read the number of modifyRecords calls observed by the fake.
    func modifyCallCount() -> Int {
        modifyRecordsCallCount
    }

    // MARK: - CloudKitDatabaseProtocol

    func fetch(
        withRecordIDs recordIDs: [CKRecord.ID]
    ) async throws -> [CKRecord.ID: Result<CKRecord, any Error>] {
        var results: [CKRecord.ID: Result<CKRecord, any Error>] = [:]
        for (index, id) in recordIDs.enumerated() {
            if index == 0, omitNextFetchResult {
                omitNextFetchResult = false
                continue
            }
            if index == 0, let code = nextFetchFailureCode {
                nextFetchFailureCode = nil
                results[id] = .failure(NSError(
                    domain: CKErrorDomain,
                    code: code.rawValue,
                    userInfo: nil
                ))
                continue
            }
            if let record = store[id] {
                results[id] = .success(record)
            } else {
                // Record absent — slot is free (not an error, just missing)
                let err = NSError(
                    domain: CKErrorDomain,
                    code: CKError.Code.unknownItem.rawValue,
                    userInfo: nil
                )
                results[id] = .failure(err)
            }
        }
        return results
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
        modifyRecordsCallCount += 1
        var saveResults: [CKRecord.ID: Result<CKRecord, any Error>] = [:]

        for (index, record) in recordsToSave.enumerated() {
            let id = record.recordID

            if index == 0, omitNextSaveResult {
                omitNextSaveResult = false
                continue
            }

            if index == 0, let code = nextSaveFailureCode {
                nextSaveFailureCode = nil
                saveResults[id] = .failure(NSError(
                    domain: CKErrorDomain,
                    code: code.rawValue,
                    userInfo: nil
                ))
                continue
            }

            if savePolicy == .ifServerRecordUnchanged {
                if let existingIdentifier = storedIdentifiers[id] {
                    // CAS check: the incoming record must be the same instance we returned from fetch
                    if existingIdentifier != ObjectIdentifier(record) {
                        // Different instance → CAS conflict (serverRecordChanged)
                        let casError = NSError(
                            domain: CKErrorDomain,
                            code: CKError.Code.serverRecordChanged.rawValue,
                            userInfo: nil
                        )
                        throw casError
                    }
                }
                // No existing record OR same instance → allow the write
            }

            store[id] = record
            storedIdentifiers[id] = ObjectIdentifier(record)
            saveResults[id] = .success(record)
        }

        return (saveResults, [:])
    }

    func fetchZoneChanges(
        inZoneWith zoneID: CKRecordZone.ID,
        since token: CKServerChangeToken?
    ) async throws -> CloudKitZoneChanges {
        return CloudKitZoneChanges(modifiedRecords: [], deletedRecordIDs: [], changeToken: nil)
    }

    func modifyRecordZones(
        saving recordZonesToSave: [CKRecordZone],
        deleting recordZoneIDsToDelete: [CKRecordZone.ID]
    ) async throws -> (
        saveResults: [CKRecordZone.ID: Result<CKRecordZone, any Error>],
        deleteResults: [CKRecordZone.ID: Result<Void, any Error>]
    ) {
        return ([:], [:])
    }

    // No-op subscription implementation. Slot registry tests do not exercise zone
    // subscriptions. Required by CloudKitDatabaseProtocol.
    func modifySubscriptions(
        saving subscriptionsToSave: [CKSubscription],
        deleting subscriptionIDsToDelete: [CKSubscription.ID]
    ) async throws -> (
        saveResults: [CKSubscription.ID: Result<CKSubscription, any Error>],
        deleteResults: [CKSubscription.ID: Result<Void, any Error>]
    ) {
        return ([:], [:])
    }
}
