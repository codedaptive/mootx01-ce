// PersistedJob.swift
// One transfer job record as persisted in the transfer-jobs.json sidecar.
//
// SIDECAR FORMAT: transfer-jobs.json
// ───────────────────────────────────────────────────────────────────────────
// {
//   "jobs": {
//     "<jobID>": {
//       "kind":        "import" | "export",
//       "planToken":   "<uuid>:<fingerprint>",
//       "stateKind":   "queued"|"running"|"waiting"|"completed"|"failed"|"cancelled",
//       "created":     "<ISO8601>",
//       "sourceURL":   "<file-URL-string>" (import only),
//       "destURL":     "<file-URL-string>" (export only),
//       "scopeToken":  "<string>" (export only),
//       "counts":      { transferred, skipped, conflicted, excluded, failed }?
//       "receipt":     "<string>"?
//       "failedReason":"<string>"?
//       "cancelStage": "beforeCommit"|"duringCommit"|"afterCommit"?
//       "cancelCounts": { ... }?
//       "processed":   <int>? (never written while running; cleared when restored as waiting)
//       "total":       <int>? (set when an import starts running; cleared when restored as waiting)
//       "waitingReason": "<reason-code>" (waiting only; required there)
//     }
//   }
// }

import Foundation

// MARK: - Persisted job (sidecar JSON)

/// One job record persisted in transfer-jobs.json.
struct PersistedJob: Codable, Sendable {
    var kind: String            // "import" | "export"
    var planToken: String
    var stateKind: String       // "queued"|"running"|"waiting"|"completed"|"failed"|"cancelled"
    var created: String         // ISO8601
    var sourceURL: String?      // import: seed file URL
    var destURL: String?        // export: destination directory URL
    var destFileName: String?   // export: filename
    var scopeToken: String?     // export: scope token
    var processed: Int?
    var total: Int?
    var countsTransferred: Int?
    var countsSkipped: Int?
    var countsConflicted: Int?
    var countsExcluded: Int?
    var countsFailed: Int?
    var receipt: String?
    var failedReason: String?
    var cancelStage: String?    // "beforeCommit"|"duringCommit"|"afterCommit"
    var cancelTransferred: Int?
    var cancelSkipped: Int?
    var cancelConflicted: Int?
    var cancelExcluded: Int?
    var cancelFailed: Int?
    var waitingReason: String?  // waiting: reason code

    /// Extract TransferJobState from persisted fields. A "waiting" record
    /// without a waitingReason is corrupt and answers like an unknown
    /// stateKind: failed{unexpected-failure}.
    func jobState() -> TransferJobState {
        switch stateKind {
        case "queued":
            return .queued
        case "running":
            return .running(processed: processed, total: total)
        case "waiting":
            guard let waitingReason else {
                return .failed(reason: "unexpected-failure", partial: nil)
            }
            return .waiting(reason: waitingReason)
        case "completed":
            let counts = TransferCounts(
                transferred: countsTransferred ?? 0,
                skipped:     countsSkipped     ?? 0,
                conflicted:  countsConflicted  ?? 0,
                excluded:    countsExcluded    ?? 0,
                failed:      countsFailed      ?? 0
            )
            return .completed(counts: counts, receipt: receipt ?? "")
        case "failed":
            let partialCounts = countsTransferred.map { _ in
                TransferCounts(
                    transferred: countsTransferred ?? 0,
                    skipped:     countsSkipped     ?? 0,
                    conflicted:  countsConflicted  ?? 0,
                    excluded:    countsExcluded    ?? 0,
                    failed:      countsFailed      ?? 0
                )
            }
            return .failed(reason: failedReason ?? "unexpected-failure", partial: partialCounts)
        case "cancelled":
            let stage = buildCancellationStage()
            return .cancelled(stage: stage)
        default:
            return .failed(reason: "unexpected-failure", partial: nil)
        }
    }

    private func buildCancellationStage() -> CancellationStage {
        let counts = TransferCounts(
            transferred: cancelTransferred ?? 0,
            skipped:     cancelSkipped     ?? 0,
            conflicted:  cancelConflicted  ?? 0,
            excluded:    cancelExcluded    ?? 0,
            failed:      cancelFailed      ?? 0
        )
        switch cancelStage {
        case "beforeCommit":
            return .beforeCommit
        case "duringCommit":
            return .duringCommit(counts: counts)
        case "afterCommit":
            return .afterCommit(counts: counts)
        default:
            return .beforeCommit
        }
    }
}
