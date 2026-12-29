// CommunityReviewCoordinator+SessionReconstruction.swift
// Rebuilding a review session from its persisted record, the completion summary, and the ISO8601 reader.

import Foundation
import LocusKit

extension CommunityReviewCoordinator {

    // MARK: - Session reconstruction

    /// Reconstruct a ReviewSession from a persisted record.
    ///
    /// Regenerates the session using CommunityReviewEngine with the stored
    /// generatedAt and the current drawer list, then overlays the persisted
    /// action states (reversalAvailable) and completion status. Nil when the
    /// stored generatedAt cannot be parsed.
    func buildSessionFromPersisted(
        sessionIDStr: String,
        persisted: PersistedSession,
        kind: ReviewKind,
        drawers: [Drawer]
    ) -> ReviewSession? {
        guard let now = parseISO8601(persisted.generatedAt) else { return nil }
        let appliedSet = Set(persisted.appliedActionIDs)
        let reversedSet = Set(persisted.reversedActionIDs)

        let completionStatus: ReviewCompletionStatus
        switch persisted.completionState {
        case "completed":
            if let sessionID = UUID(uuidString: sessionIDStr),
               let completedAtStr = persisted.completedAt,
               let completedAt = parseISO8601(completedAtStr),
               let summary = persisted.completionSummary {
                let receipt = ReviewCompletionReceipt(
                    sessionID: sessionID,
                    completedAt: completedAt,
                    summary: summary
                )
                completionStatus = .completed(receipt: receipt)
            } else {
                completionStatus = .completed(receipt: ReviewCompletionReceipt(
                    sessionID: UUID(uuidString: sessionIDStr) ?? UUID(),
                    completedAt: Date(),
                    summary: "Completed."
                ))
            }
        case "notStarted":
            completionStatus = .notStarted
        default:
            completionStatus = .inProgress
        }

        // "now" is the persisted generatedAt. The session id derives from
        // kind + generatedAt + the current drawers' fingerprint, so the
        // regenerated session has the stored id only while that fingerprint
        // equals the stored sourceEstateState; reviewSession replaces the
        // session when it does not.
        return CommunityReviewEngine.generateSession(
            kind: kind,
            drawers: drawers,
            now: now,
            appliedActionIDs: appliedSet,
            reversedActionIDs: reversedSet,
            completionStatus: completionStatus
        )
    }

    // MARK: - Completion summary

    func buildCompletionSummary(kind: String, appliedCount: Int, resolvedCount: Int) -> String {
        var parts: [String] = ["\(kind.capitalized) review completed"]
        if appliedCount > 0 {
            parts.append("with \(appliedCount) action\(appliedCount == 1 ? "" : "s")")
        }
        if resolvedCount > 0 {
            parts.append("and \(resolvedCount) duplicate resolution\(resolvedCount == 1 ? "" : "s")")
        }
        return parts.joined(separator: " ") + "."
    }

    // MARK: - ISO8601 parse helper

    /// Parse an ISO8601 string back to a Date.
    ///
    /// Uses the same format options as iso8601Encode() (withFractionalSeconds).
    /// Returns nil if the string cannot be parsed.
    func parseISO8601(_ str: String) -> Date? {
        let fmt = ISO8601DateFormatter()
        fmt.formatOptions = [.withInternetDateTime, .withFractionalSeconds]
        if let d = fmt.date(from: str) { return d }
        // Fallback for strings written without fractional seconds.
        let fmt2 = ISO8601DateFormatter()
        fmt2.formatOptions = [.withInternetDateTime]
        return fmt2.date(from: str)
    }
}
