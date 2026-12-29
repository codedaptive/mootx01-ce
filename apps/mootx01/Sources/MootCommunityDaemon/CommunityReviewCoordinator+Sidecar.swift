// CommunityReviewCoordinator+Sidecar.swift
// Reading and atomically writing the review-state.json sidecar (CORE-05).
// SIDECAR: review-state.json
// ────────────────────────────────────────────────────────────────────────
// { "sessions": { "<sessionID>@<unlock scope>": { ... PersistedSession ... } } }
// (the key scopes each session to the caller unlock it was built under; see
// PersistedReviewState)
//
// PersistedSession fields:
//   kind              : string     ("morning" | "endOfDay" | "weekly")
//   generatedAt       : string     (ISO8601)
//   sourceEstateState : string     (sha256:{hex}:{count})
//   appliedActionIDs  : [string]   (UUIDs of applied actions)
//   reversedActionIDs : [string]   (UUIDs of applied-then-reversed actions)
//   resolvedGroupIDs  : [string]   (UUIDs of resolved duplicate groups)
//   completionState   : string     ("notStarted" | "inProgress" | "completed")
//   completedAt       : string?    (ISO8601, present when completionState = "completed")
//   completionSummary : string?    (present when completionState = "completed")
//
// Atomic write (write .tmp then rename) ensures a crash mid-write never
// corrupts the sidecar.

import Foundation
import MootProductIdentity
import OSLog

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "MootCommunityDaemon.Review")

extension CommunityReviewCoordinator {

    // MARK: - Sidecar persistence

    /// Read the current review state from disk.
    ///
    /// Returns an empty state if the file doesn't exist or is unparseable.
    /// Fail-open on read (missing file is a valid empty state).
    func readState() -> PersistedReviewState {
        guard let data = try? Data(contentsOf: reviewStateURL) else {
            return PersistedReviewState(sessions: [:])
        }
        guard let decoded = try? JSONDecoder().decode(PersistedReviewState.self, from: data) else {
            log.warning("review: state file parse failed — treating as empty")
            return PersistedReviewState(sessions: [:])
        }
        return decoded
    }

    /// Write the updated review state atomically.
    ///
    /// Atomic: write to .tmp then rename. A crash mid-write never corrupts
    /// the sidecar. When the .tmp write or the replace fails, the state is
    /// written atomically straight to the sidecar instead. If that fails too,
    /// the existing sidecar is preserved, the failure is logged, and the
    /// error is thrown so the endpoint answers it as a failure (S-648).
    func writeState(_ state: PersistedReviewState) throws(ReviewStateWriteError) {
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.sortedKeys, .prettyPrinted]
        let data: Data
        do {
            data = try encoder.encode(state)
        } catch {
            log.error("review: state encode failed: \(error, privacy: .public)")
            throw .encode(String(describing: error))
        }
        let tmpURL = reviewStateURL.appendingPathExtension("tmp")
        do {
            try data.write(to: tmpURL, options: .atomic)
            _ = try FileManager.default.replaceItemAt(reviewStateURL, withItemAt: tmpURL)
        } catch {
            do {
                try data.write(to: reviewStateURL, options: .atomic)
                try? FileManager.default.removeItem(at: tmpURL)
            } catch {
                log.error("review: state write failed: \(error, privacy: .public)")
                throw .io(String(describing: error))
            }
        }
    }
}
