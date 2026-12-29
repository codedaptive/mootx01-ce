// PushResults.swift
//
// Processes the per-record result dictionaries from a
// modifyRecords(atomically: false) call and classifies each result via
// CKErrorClass.classify into one of four outcome buckets.
//
// DESIGN — pure function:
// process(saveResults:recordToEntryID:classifyError:) takes data, performs no
// CloudKit operations, and returns a PushOutcome value (PushOutcome.swift). This makes the function
// unit-testable with synthetic result dictionaries without needing a live
// CloudKit container. PushCycle.swift owns the effectful outer loop that
// applies the outcome to the outbox.
//
// CONFLICT RESOLUTION:
// serverRecordChanged entries go to retryIDs. The next push cycle pulls before
// it sends, and the pull applies the server record under LWW. The outbox entry
// is then either stale (server wins, no re-push) or still live (local wins). No
// re-fetch happens here: fetching would couple PushResults to the CloudKit
// database and break its pure-function shape.
//
// RECLAIM:
// A per-record .reclaim error sets PushOutcome.reclaimNeeded to the first such
// ReclaimKind. The entry goes to retryIDs, not parkedIDs, because a reclaim
// clears the precondition the entry is waiting on. PushCycle logs reclaimNeeded;
// it does not execute the reclaim.
//
// RETRY-AFTER:
// Among mapped retryableBackoff failures, the largest usable retryAfterSeconds
// hint becomes PushOutcome.retryAfterFloorMs. NaN, zero and negative hints are
// ignored. Each hint is converted to milliseconds and clamped through
// clampedRetryFloorMs (cap 300 s) before narrowing to Int64. PushCycle keeps
// the result as the pending floor the next push waits out.

import Foundation
import CloudKit

// MARK: - PushResults

/// Stateless namespace for per-record result processing.
public enum PushResults {

    /// Classify the per-record save results from a modifyRecords call.
    ///
    /// - Parameters:
    ///   - saveResults: The `saveResults` dictionary from the modifyRecords tuple.
    ///     Maps `CKRecord.ID → Result<CKRecord, Error>`. Produced by
    ///     `CKDatabase.modifyRecords(saving:deleting:savePolicy:atomically:)` with
    ///     `atomically: false`.
    ///   - recordToEntryID: A mapping from the `CKRecord.ID` used for each saved
    ///     record to the corresponding outbox entry `UUID`. Built in PushCycle
    ///     alongside the encoded `CKRecord` array. Records absent from this map
    ///     (e.g. CloudKit-internal diagnostic records) are silently skipped.
    ///   - classifyError: Classifies an Error into a CKErrorClass. Defaults to
    ///     `CKErrorClass.classify(_:)`; supply a scripted closure in tests to
    ///     inject specific CKError codes without constructing real CKError objects.
    public static func process(
        saveResults: [CKRecord.ID: Result<CKRecord, Error>],
        recordToEntryID: [CKRecord.ID: UUID],
        classifyError: (Error) -> CKErrorClass = CKErrorClass.classify(_:)
    ) -> PushOutcome {
        var confirmedIDs: [UUID] = []
        var retryIDs: [UUID] = []
        var parkedIDs: [UUID] = []
        var reclaimNeeded: ReclaimKind? = nil
        var retryAfterFloorMs: Int64? = nil

        for (recordID, result) in saveResults {
            guard let entryID = recordToEntryID[recordID] else {
                // No outbox entry for this CKRecord.ID — CloudKit may include
                // internal or metadata records we didn't push. Skip safely.
                continue
            }

            switch result {
            case .success:
                // CloudKit accepted the record. Confirm (remove from outbox).
                confirmedIDs.append(entryID)

            case .failure(let error):
                switch classifyError(error) {
                case .retryableBackoff(let retryAfter):
                    // Transient: leave in outbox, increment retry_count.
                    retryIDs.append(entryID)
                    if let retryAfter, !retryAfter.isNaN, retryAfter > 0 {
                        // Clamp before narrowing: positive hints may overflow milliseconds.
                        let floorMs = clampedRetryFloorMs(retryAfter * 1_000)
                        retryAfterFloorMs = max(retryAfterFloorMs ?? 0, floorMs)
                    }

                case .reclaim(let kind):
                    // Zone or token invalid. The entry is still valid and needs a
                    // reclaim before re-push. Only the first ReclaimKind is kept.
                    if reclaimNeeded == nil { reclaimNeeded = kind }
                    retryIDs.append(entryID)

                case .conflict:
                    // serverRecordChanged. The next push's pull resolves it by LWW.
                    // Stays in the outbox, retry_count incremented.
                    retryIDs.append(entryID)

                case .permanent:
                    // Unrecoverable: park the entry.
                    parkedIDs.append(entryID)
                }
            }
        }

        return PushOutcome(
            confirmedIDs: confirmedIDs,
            retryIDs: retryIDs,
            parkedIDs: parkedIDs,
            reclaimNeeded: reclaimNeeded,
            retryAfterFloorMs: retryAfterFloorMs
        )
    }
}
