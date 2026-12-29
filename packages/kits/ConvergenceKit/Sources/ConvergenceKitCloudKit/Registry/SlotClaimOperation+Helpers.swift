// SlotClaimOperation+Helpers.swift
//
// The registry fetch and compare-and-swap save behind SlotClaimOperation.claim(preferring:).

import Foundation
import CloudKit
import ConvergenceKit
import SubstrateTypes

extension SlotClaimOperation {

    // MARK: - Helpers

    /// Fetch all 15 slot records and build a RegistrySnapshot.
    func fetchSnapshot() async throws -> RegistrySnapshot {
        let ids = SlotRecordMapping.allRecordIDs(zoneID: zoneID)
        let results: [CKRecord.ID: Result<CKRecord, any Error>]
        do {
            results = try await database.fetch(withRecordIDs: ids)
        } catch {
            throw SyncError.transportFailure(detail: "slot registry fetch: \(error)")
        }

        var slots: [DeviceSlot] = []
        var recordsBySlot: [Int: CKRecord] = [:]

        for id in ids {
            guard let result = results[id] else {
                throw SyncError.transportFailure(
                    detail: "slot registry fetch: missing result for \(id.recordName)"
                )
            }
            switch result {
            case .success(let record):
                do {
                    let slot = try SlotRecordMapping.slot(from: record)
                    slots.append(slot)
                    recordsBySlot[slot.slot] = record
                } catch {
                    throw SyncError.decodingFailure(
                        detail: "slot registry fetch \(id.recordName): \(error)"
                    )
                }
            case .failure(let error):
                // CloudKit represents an absent requested record as unknownItem.
                // Every other per-record failure is operational, not a free slot.
                guard isCloudKitError(error, code: .unknownItem) else {
                    throw SyncError.transportFailure(
                        detail: "slot registry fetch \(id.recordName): \(error)"
                    )
                }
            }
        }

        return RegistrySnapshot(table: SlotTable(slots: slots), recordsBySlot: recordsBySlot)
    }

    /// Perform a compare-and-swap save of `record` using `.ifServerRecordUnchanged`.
    ///
    /// Returns `true` if the requested record's save result succeeded, `false`
    /// only when that result is `serverRecordChanged` (another device modified
    /// the record between our fetch and our save).
    ///
    /// All other errors are rethrown as `SyncError.transportFailure`.
    func casModify(record: CKRecord) async throws -> Bool {
        let saveResults: [CKRecord.ID: Result<CKRecord, any Error>]
        do {
            saveResults = try await database.modifyRecords(
                saving: [record],
                deleting: [],
                savePolicy: .ifServerRecordUnchanged,
                atomically: false
            ).saveResults
        } catch {
            if isServerRecordChanged(error, recordID: record.recordID) {
                return false
            }
            throw SyncError.transportFailure(detail: "slot CAS save: \(error)")
        }

        guard let saveResult = saveResults[record.recordID] else {
            throw SyncError.transportFailure(
                detail: "slot CAS save: missing result for \(record.recordID.recordName)"
            )
        }

        switch saveResult {
        case .success:
            return true
        case .failure(let error):
            if isServerRecordChanged(error, recordID: record.recordID) {
                return false
            }
            throw SyncError.transportFailure(
                detail: "slot CAS save \(record.recordID.recordName): \(error)"
            )
        }
    }

    /// Return whether `error` is the CAS-conflict outcome for `recordID`.
    ///
    /// CloudKit may surface the conflict directly or inside a top-level
    /// `partialFailure`. Only the requested record's result is authoritative.
    private func isServerRecordChanged(_ error: any Error, recordID: CKRecord.ID) -> Bool {
        if isCloudKitError(error, code: .serverRecordChanged) {
            return true
        }
        let nsError = error as NSError
        guard nsError.domain == CKErrorDomain,
              nsError.code == CKError.Code.partialFailure.rawValue,
              let partialErrors = nsError.userInfo[CKPartialErrorsByItemIDKey]
                as? [AnyHashable: any Error],
              let recordError = partialErrors[recordID]
        else {
            return false
        }
        let recordNSError = recordError as NSError
        return recordNSError.domain == CKErrorDomain
            && recordNSError.code == CKError.Code.serverRecordChanged.rawValue
    }

    /// Return whether a CloudKit or NSError value has the requested code.
    private func isCloudKitError(_ error: any Error, code: CKError.Code) -> Bool {
        let nsError = error as NSError
        return nsError.domain == CKErrorDomain && nsError.code == code.rawValue
    }
}
