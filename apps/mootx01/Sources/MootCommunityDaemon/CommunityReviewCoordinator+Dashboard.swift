// CommunityReviewCoordinator+Dashboard.swift
// The moot_community_review_dashboard endpoint and the per-kind ReviewMode it derives (CORE-05).

import Foundation
import AriaMCP
import ServingLib

extension CommunityReviewCoordinator {

    // MARK: - Endpoint: moot_community_review_dashboard

    /// Return the current dashboard showing all three review kinds.
    ///
    /// This is read-only — never mutates the sidecar or the estate.
    /// Each kind's status is derived from the persisted state:
    ///   - No session or notStarted → "due" (review is pending)
    ///   - inProgress → "inProgress" with sessionID
    ///   - completed → "completed" with receipt
    /// It lists only sessions built under the caller's `unlock`.
    public func dashboard(unlock: CommunityReviewUnlock) async -> JSONValue {
        let state = readState()
        let modes = ReviewKind.allCases.map { kind -> ReviewMode in
            modeFor(kind: kind, in: state, unlock: unlock)
        }
        return ReviewDashboard(modes: modes).toJSONValue()
    }

    // MARK: - Dashboard helpers

    /// Derive the ReviewMode for a given kind from the persisted state.
    private func modeFor(kind: ReviewKind, in state: PersistedReviewState,
                         unlock: CommunityReviewUnlock) -> ReviewMode {
        let kindRaw = kind.rawValue
        // Find a session for this kind built under the caller's unlock: an
        // in-progress one if any exists, else a completed one. The sessions
        // come from a dictionary, so among several completed sessions of one
        // kind the one shown is not chosen by date.
        let kindSessions = Self.sessions(in: state, for: unlock).filter { $0.session.kind == kindRaw }

        if let (sessionIDStr, _) = kindSessions.first(where: { $0.session.completionState == "inProgress" }) {
            guard let sessionID = UUID(uuidString: sessionIDStr) else {
                return ReviewMode.due(kind: kind)
            }
            return ReviewMode.inProgress(kind: kind, sessionID: sessionID)
        }

        if let (sessionIDStr2, persisted) = kindSessions.first(where: { $0.session.completionState == "completed" }) {
            guard let sessionID = UUID(uuidString: sessionIDStr2),
                  let completedAtStr = persisted.completedAt,
                  let completedAt = parseISO8601(completedAtStr),
                  let summary = persisted.completionSummary
            else {
                return ReviewMode.available(kind: kind)
            }
            let receipt = ReviewCompletionReceipt(
                sessionID: sessionID,
                completedAt: completedAt,
                summary: summary
            )
            return ReviewMode.completed(kind: kind, receipt: receipt)
        }

        // No session exists — review is due.
        return ReviewMode.due(kind: kind)
    }
}
