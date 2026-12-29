// pushZoneBatch.swift
// The exact-batch push function; its contract is in the ZonePushProof.swift header.

import Foundation
import CloudKit
import ConvergenceKit
import SubstrateTypes

// MARK: - pushZoneBatch

/// Push an explicit prepared batch of records and tombstone IDs to CloudKit
/// and return a typed proof of per-record outcomes.
///
/// The proof is derived entirely from what the database protocol actually
/// returned — no fabricated receipts. See ZonePushProof.swift header for
/// the full truthfulness contract.
///
/// - Parameters:
///   - records: CKRecords to save. Must all reside in `zoneID`. A repeated
///     `recordID` is not detected: the mismatch check compares sets of record IDs.
///   - deletions: Record IDs to delete. Must all reside in `zoneID`.
///   - batchFingerprint: Opaque caller-supplied identifier for this batch
///     (e.g. SHA-256 of the batch contents). Echoed in the proof unchanged.
///   - manifest: Manifest binding — `hlcWireRepresentation` drives decode
///     of the returned CKRecords. `schemaVersion` is not checked here.
///   - database: Injectable database seam. Provide a fake in tests; production
///     callers can use `CKContainer(identifier: containerIdentifier).privateCloudDatabase`.
///
/// - Returns: A `ZonePushProof` with per-record outcomes, success HLC floor,
///   echoed fingerprint, and partial-failure summary (nil on full success).
///
/// - Throws:
///   - `ZonePushProofError.resultMismatch` if the protocol's result set does not
///     match the submitted batch (extra or missing IDs).
///   - `ZonePushProofError.decodeFailure` if a successfully saved CKRecord cannot
///     be decoded.
///   - Transport errors from `modifyRecords` propagate as-is.
public func pushZoneBatch(
    records: [CKRecord],
    deletions: [CKRecord.ID],
    batchFingerprint: Data,
    manifest: SyncManifest,
    database: any CloudKitDatabaseProtocol
) async throws -> ZonePushProof {
    let representation = manifest.hlcWireRepresentation

    // Compute expected record and deletion ID sets for result/batch mismatch checks.
    let expectedSaveIDs = Set(records.map(\.recordID))
    let expectedDeleteIDs = Set(deletions)

    // Push the batch via the protocol seam.
    // savePolicy: .changedKeys — see ZonePushProof.swift header for full rationale (unconditional
    // upsert, LWW-safe, idempotent retry, consistent with PushCycle).
    // atomically: true — request batch atomicity; proof still reports per-record
    // outcomes from whatever the protocol actually returned.
    let result = try await database.modifyRecords(
        saving: records,
        deleting: deletions,
        savePolicy: .changedKeys,
        atomically: true
    )

    // MISMATCH CHECK — save results.
    // The protocol must return exactly one outcome per submitted save record.
    // Extra IDs (in results but not in batch) indicate a protocol violation.
    // Missing IDs (in batch but not in results) indicate a dropped record.
    let actualSaveIDs = Set(result.saveResults.keys)
    if actualSaveIDs != expectedSaveIDs {
        let extra = actualSaveIDs.subtracting(expectedSaveIDs).map(\.recordName).sorted()
        let missing = expectedSaveIDs.subtracting(actualSaveIDs).map(\.recordName).sorted()
        throw ZonePushProofError.resultMismatch(
            detail: "save results mismatch — extra: \(extra), missing: \(missing)"
        )
    }

    // MISMATCH CHECK — delete results.
    let actualDeleteIDs = Set(result.deleteResults.keys)
    if actualDeleteIDs != expectedDeleteIDs {
        let extra = actualDeleteIDs.subtracting(expectedDeleteIDs).map(\.recordName).sorted()
        let missing = expectedDeleteIDs.subtracting(actualDeleteIDs).map(\.recordName).sorted()
        throw ZonePushProofError.resultMismatch(
            detail: "delete results mismatch — extra: \(extra), missing: \(missing)"
        )
    }

    // Build per-record outcomes from the actual protocol results.
    var recordOutcomes: [String: ZoneRecordPushOutcome] = [:]
    var successHLCs: [HLC] = []
    var failedSaveCount = 0
    var failedDeleteCount = 0

    // Save outcomes.
    for (recordID, saveResult) in result.saveResults {
        switch saveResult {
        case .success(let savedRecord):
            // Decode the returned CKRecord representation-aware to extract the HLC.
            // We decode the record the protocol returned, not the record we sent —
            // this is the truthfulness invariant: the HLC comes from the server's
            // acknowledgement, not the client's input.
            let decoded: DecodedRecord
            do {
                decoded = try CKRecordMapping.decode(savedRecord, representation: representation)
            } catch {
                throw ZonePushProofError.decodeFailure(
                    recordName: recordID.recordName,
                    underlying: error
                )
            }
            recordOutcomes[recordID.recordName] = .saved(hlc: decoded.hlc)
            successHLCs.append(decoded.hlc)
        case .failure(let error):
            recordOutcomes[recordID.recordName] = .failed(error: error)
            failedSaveCount += 1
        }
    }

    // Delete outcomes.
    for (recordID, deleteResult) in result.deleteResults {
        switch deleteResult {
        case .success:
            recordOutcomes[recordID.recordName] = .deleted
        case .failure(let error):
            recordOutcomes[recordID.recordName] = .failed(error: error)
            failedDeleteCount += 1
        }
    }

    // Compute the success HLC floor over all successfully saved records.
    // Tombstone CKRecords pushed as saves (engine's typed-tombstone path) will
    // decode to an HLC and appear as `.saved(hlc:)` outcomes — their delete HLC
    // contributes to the floor. Raw CKRecord.ID deletes appear as `.deleted` and
    // have no HLC to contribute (matching the ZoneSnapshot floor semantics).
    let successHLCFloor = successHLCs.max() ?? .zero

    // Partial failure summary: non-nil only when at least one record or delete failed.
    let partialFailureSummary: ZonePartialFailureSummary? =
        (failedSaveCount > 0 || failedDeleteCount > 0)
        ? ZonePartialFailureSummary(
            failedSaveCount: failedSaveCount,
            failedDeleteCount: failedDeleteCount
        )
        : nil

    return ZonePushProof(
        recordOutcomes: recordOutcomes,
        successHLCFloor: successHLCFloor,
        batchFingerprint: batchFingerprint,
        partialFailureSummary: partialFailureSummary
    )
}
