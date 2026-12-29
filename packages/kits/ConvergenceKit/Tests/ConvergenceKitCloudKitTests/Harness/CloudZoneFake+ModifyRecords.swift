// CloudZoneFake+ModifyRecords.swift
//
// CloudZoneFake's record saves and deletions: modifyRecords and its partial-fault
// path. Over 150 lines because it is one protocol method and the private helper
// only it calls; splitting them apart would widen the helper's access.
//
// CAS semantics (ifServerRecordUnchanged):
//   Uses ObjectIdentifier to proxy the CloudKit server change tag. A fetched CKRecord
//   is the same object returned from the store; saving it (mutated in-place) passes the
//   check. A different object for an existing ID fails with serverRecordChanged;
//   a record with no stored ID passes.
//   This approximates CloudKit CAS for the fixture; it does not track real server
//   change tags or isolate mutations made through a fetched record reference.
//
// HLC-aware merge (changedKeys, data records):
//   Only updates the stored record when incoming moot_sync_hlc >= existing moot_sync_hlc,
//   compared as HLC values read from wireBytes or, failing that, the legacy packed
//   NSNumber. Stale pushes lose silently, matching real CloudKit LWW semantics in the
//   convergence engine.

import Foundation
import CloudKit
import ConvergenceKit
import SubstrateTypes
import ConvergenceKitCloudKit

extension CloudZoneFake {

    /// Save or delete records using object-identity CAS or HLC-aware data merging.
    /// Data-containing saves consume `.modifyRecords` faults; slot-only saves do not.
    /// Partial faults return per-record failures and apply no record-ID deletions.
    /// `atomically` does not provide rollback in this fake.
    public func modifyRecords(
        saving recordsToSave: [CKRecord],
        deleting recordIDsToDelete: [CKRecord.ID],
        savePolicy: CKModifyRecordsOperation.RecordSavePolicy,
        atomically: Bool
    ) async throws -> (
        saveResults: [CKRecord.ID: Result<CKRecord, any Error>],
        deleteResults: [CKRecord.ID: Result<Void, any Error>]
    ) {
        // Fault injection applies only to batches with at least one data record. Slot-registry
        // heartbeats are transparent to data-push faults: otherwise a .partialBatchFailure meant
        // for a data push would be consumed by the heartbeat, and the data push would get no fault.
        callCount += 1
        let hasDataRecords = recordsToSave.contains {
            $0.recordType != SlotRecordMapping.recordType
        }
        if hasDataRecords { dataModifyCallCount += 1 }

        if hasDataRecords, let fault = await faults?.nextFault(for: .modifyRecords) {
            // Partial faults return through applyPartialBatch without throwing, with the
            // first `count` DATA records marked as per-record failures and the store left
            // untouched for them. PushResults.process sees individual failure Results in
            // saveResults and increments retry_count for those outbox entries.
            switch fault {
            case .partialBatchFailure(let failCount):
                return applyPartialBatch(
                    recordsToSave,
                    failCount: failCount,
                    perRecordError: NSError(
                        domain: CKErrorDomain,
                        code: CKError.Code.networkUnavailable.rawValue,
                        userInfo: nil
                    )
                )
            case .partialBatchRateLimit(let failCount, let retryAfter):
                // The server's retry-after hint rides on each failing record, as CloudKit
                // reports it for a rate-limited save.
                return applyPartialBatch(
                    recordsToSave,
                    failCount: failCount,
                    perRecordError: CKError(
                        .requestRateLimited,
                        userInfo: [CKErrorRetryAfterKey: NSNumber(value: retryAfter)]
                    )
                )
            default:
                throw FaultInjector.makeError(for: fault)
            }
        }

        var saveResults: [CKRecord.ID: Result<CKRecord, any Error>] = [:]

        for record in recordsToSave {
            let id = record.recordID

            if savePolicy == .ifServerRecordUnchanged {
                // CAS: an absent ID or the stored instance passes; a different
                // instance for an existing ID fails.
                if let existingIdent = storedIdentifiers[id],
                   existingIdent != ObjectIdentifier(record) {
                    let casError = NSError(
                        domain: CKErrorDomain,
                        code: CKError.Code.serverRecordChanged.rawValue,
                        userInfo: nil
                    )
                    throw casError
                }
            } else {
                // .changedKeys: HLC-aware merge for data records.
                // Slot-registry records have no moot_sync_hlc field;
                // allow them to overwrite unconditionally.
                if record.recordType != SlotRecordMapping.recordType, let existing = store[id] {
                    let inHLC = Self.clock(record)
                            let exHLC = Self.clock(existing)
                    if inHLC < exHLC {
                        // Stale push: existing record wins; acknowledge without updating.
                        saveResults[id] = .success(existing)
                        continue
                    }
                }
            }

            store[id] = record
            storedIdentifiers[id] = ObjectIdentifier(record)
            saveResults[id] = .success(record)
        }

        // The engine writes typed tombstone CKRecords, not CKRecord.ID deletions. Record-ID
        // deletions are handled here for any test that drives them directly.
        var deleteResults: [CKRecord.ID: Result<Void, any Error>] = [:]
        for id in recordIDsToDelete {
            store.removeValue(forKey: id)
            storedIdentifiers.removeValue(forKey: id)
            deleteResults[id] = .success(())
        }

        return (saveResults, deleteResults)
    }

    /// Apply a per-record fault to a batch: the first `failCount` DATA records fail with
    /// `perRecordError` and leave the store untouched. Slot-registry records and the remaining
    /// data records take the normal HLC-aware path. Only data records use up the failure
    /// budget, so slot heartbeats never consume it. Deletions are not applied on this path.
    private func applyPartialBatch(
        _ records: [CKRecord],
        failCount: Int,
        perRecordError: any Error
    ) -> (
        saveResults: [CKRecord.ID: Result<CKRecord, any Error>],
        deleteResults: [CKRecord.ID: Result<Void, any Error>]
    ) {
        var partialResults: [CKRecord.ID: Result<CKRecord, any Error>] = [:]
        var dataFailIdx = 0
        for record in records {
            let id = record.recordID
            let isSlot = record.recordType == SlotRecordMapping.recordType
            if !isSlot && dataFailIdx < failCount {
                partialResults[id] = .failure(perRecordError)
                dataFailIdx += 1
            } else {
                // Normal HLC-aware merge for slot records and non-failing data records.
                if !isSlot, let existing = store[id] {
                    let inHLC = Self.clock(record)
                    let exHLC = Self.clock(existing)
                    if inHLC < exHLC {
                        partialResults[id] = .success(existing)
                        continue
                    }
                }
                store[id] = record
                storedIdentifiers[id] = ObjectIdentifier(record)
                partialResults[id] = .success(record)
            }
        }
        return (partialResults, [:])
    }
}
