// CommunityReviewCoordinator+CompleteSession.swift
// The moot_community_review_complete endpoint and its durable receipt (CORE-05).

import Foundation
import MootProductIdentity
import OSLog
import AriaMCP
import ServingLib

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "MootCommunityDaemon.Review")

extension CommunityReviewCoordinator {

    // MARK: - Endpoint: moot_community_review_complete

    /// Complete a review session and return a durable receipt.
    ///
    /// Preconditions:
    ///   1. sessionID must exist → else refused.
    ///   2. Session must not already be completed → refused (return stored receipt).
    ///   3. Mark session completed; persist receipt; return receipt. A failed
    ///      write → failed(unexpected-failure) (S-648).
    ///
    /// The receipt is stored durably so a new coordinator instance can return
    /// it without re-running the session.
    ///
    /// Only a session built under the caller's `unlock` can be completed; any
    /// other id is refused as unknown.
    public func completeSession(sessionID: UUID, unlock: CommunityReviewUnlock, now: Date) async -> JSONValue {
        let sessionIDStr = sessionID.uuidString.lowercased()
        var state = readState()

        // 1. Session must exist.
        guard var persisted = state.sessions[Self.sidecarKey(sessionIDStr, unlock)] else {
            return ReviewCompleteOutcome.refused(reason: "action-refused").toJSONValue()
        }

        // 2. Already completed → refused (cannot re-complete).
        if persisted.completionState == "completed" {
            return ReviewCompleteOutcome.refused(reason: "action-refused").toJSONValue()
        }

        // 3. Build receipt and mark completed.
        let appliedCount = persisted.appliedActionIDs.count
        let resolvedCount = persisted.resolvedGroupIDs.count
        let summary = buildCompletionSummary(
            kind: persisted.kind,
            appliedCount: appliedCount,
            resolvedCount: resolvedCount
        )
        let completedAt = now
        let receipt = ReviewCompletionReceipt(
            sessionID: sessionID,
            completedAt: completedAt,
            summary: summary
        )

        persisted.completionState = "completed"
        persisted.completedAt = iso8601Encode(completedAt)
        persisted.completionSummary = summary
        state.sessions[Self.sidecarKey(sessionIDStr, unlock)] = persisted
        do {
            try writeState(state)
        } catch {
            return ReviewCompleteOutcome.failed(reason: "unexpected-failure").toJSONValue()
        }

        log.debug("review_complete: completed sessionID=\(sessionIDStr, privacy: .public)")
        return ReviewCompleteOutcome.completed(receipt: receipt).toJSONValue()
    }
}
