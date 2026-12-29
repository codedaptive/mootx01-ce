// CloudZoneFake+CloudKitDatabaseProtocol.swift
//
// CloudZoneFake's record fetches, zone pulls, zone saves and subscription changes.
// modifyRecords is in CloudZoneFake+ModifyRecords.swift.
//
// fetchZoneChanges:
//   Always returns ALL stored records for the requested zone (full re-pull), with
//   changeToken: nil. Returns slot-registry records alongside application data
//   so the production pull-path metadata filter is exercised by integration tests.

import Foundation
import CloudKit
import ConvergenceKit
import SubstrateTypes
import ConvergenceKitCloudKit

extension CloudZoneFake {

    /// Fetch stored records by ID, returning `unknownItem` for missing IDs.
    /// Consumes one queued `.fetch` fault before reading the store.
    public func fetch(
        withRecordIDs recordIDs: [CKRecord.ID]
    ) async throws -> [CKRecord.ID: Result<CKRecord, any Error>] {
        callCount += 1
        if let fault = await faults?.nextFault(for: .fetch) {
            throw FaultInjector.makeError(for: fault)
        }
        var results: [CKRecord.ID: Result<CKRecord, any Error>] = [:]
        for id in recordIDs {
            if let record = store[id] {
                results[id] = .success(record)
            } else {
                // Absent record: slot is free or data record not yet pushed.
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

    /// Return all current records and scripted legacy deletions in the zone.
    /// Ignores `token`, returns a nil change token, and consumes `.fetchZoneChanges` faults.
    public func fetchZoneChanges(
        inZoneWith zoneID: CKRecordZone.ID,
        since token: CKServerChangeToken?
    ) async throws -> CloudKitZoneChanges {
        callCount += 1
        if let fault = await faults?.nextFault(for: .fetchZoneChanges) {
            throw FaultInjector.makeError(for: fault)
        }
        // Full re-pull: return all records for this zone, including slot metadata.
        // PullCycle owns the production filter that prevents registry records from
        // entering application decoding; returning them here exercises that boundary.
        // changeToken is always nil — the fake does not track incremental changes;
        // every pull fetches the current full zone state. The pull path handles
        // repeated records according to each table's conflict policy: the LWW gate
        // skips localHLC >= incomingHLC, and sync-tagged writes prevent echo into
        // the outbox (including inserts and deletes, not just upserts).
        let records = store.values.filter { $0.recordID.zoneID == zoneID }
        return CloudKitZoneChanges(
            modifiedRecords: Array(records),
            deletedRecordIDs: legacyDeletedIDs.filter { $0.zoneID == zoneID },
            changeToken: nil
        )
    }

    /// Acknowledge zone saves without tracking zones or applying zone deletions.
    /// Consumes one queued `.modifyRecordZones` fault before returning save results.
    public func modifyRecordZones(
        saving recordZonesToSave: [CKRecordZone],
        deleting recordZoneIDsToDelete: [CKRecordZone.ID]
    ) async throws -> (
        saveResults: [CKRecordZone.ID: Result<CKRecordZone, any Error>],
        deleteResults: [CKRecordZone.ID: Result<Void, any Error>]
    ) {
        callCount += 1
        if let fault = await faults?.nextFault(for: .modifyRecordZones) {
            throw FaultInjector.makeError(for: fault)
        }
        // Zones are not tracked in the fake; always succeed.
        var saveResults: [CKRecordZone.ID: Result<CKRecordZone, any Error>] = [:]
        for zone in recordZonesToSave {
            saveResults[zone.zoneID] = .success(zone)
        }
        return (saveResults, [:])
    }

    /// Save subscriptions by ID or remove them, returning per-subscription results.
    /// Subscription changes are idempotent and do not consume scripted faults.
    public func modifySubscriptions(
        saving subscriptionsToSave: [CKSubscription],
        deleting subscriptionIDsToDelete: [CKSubscription.ID]
    ) async throws -> (
        saveResults: [CKSubscription.ID: Result<CKSubscription, any Error>],
        deleteResults: [CKSubscription.ID: Result<Void, any Error>]
    ) {
        callCount += 1
        // Record saves — idempotent: saving the same subscription ID again
        // overwrites the existing entry, matching real CloudKit semantics.
        var saveResults: [CKSubscription.ID: Result<CKSubscription, any Error>] = [:]
        for sub in subscriptionsToSave {
            savedSubscriptions[sub.subscriptionID] = sub
            saveResults[sub.subscriptionID] = .success(sub)
        }
        // Record deletes.
        var deleteResults: [CKSubscription.ID: Result<Void, any Error>] = [:]
        for id in subscriptionIDsToDelete {
            savedSubscriptions.removeValue(forKey: id)
            deleteResults[id] = .success(())
        }
        return (saveResults, deleteResults)
    }
}
