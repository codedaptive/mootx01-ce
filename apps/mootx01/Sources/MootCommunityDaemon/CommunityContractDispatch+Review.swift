// CommunityContractDispatch+Review.swift
// Review-family routing to the review coordinator (CORE-05).

import AriaMCP
import Foundation
import ServingLib

extension CommunityContractDispatch {
    // MARK: - Review routing (CORE-05)

    /// Returns `blocked{daemon-blocked}` as ReviewSessionOutcome when no coordinator.
    private var reviewSessionUnavailable: JSONValue {
        ReviewSessionOutcome.blocked(reason: "daemon-blocked").toJSONValue()
    }

    /// Returns `refused{daemon-blocked}` as ReviewActionOutcome when no coordinator.
    private var reviewActionUnavailable: JSONValue {
        ReviewActionOutcome.refused(reason: "daemon-blocked").toJSONValue()
    }

    /// Returns `refused{daemon-blocked}` as ReviewCompleteOutcome when no coordinator.
    private var reviewCompleteUnavailable: JSONValue {
        ReviewCompleteOutcome.refused(reason: "daemon-blocked").toJSONValue()
    }

    func reviewDashboard(unlock: CommunityReviewUnlock) async -> JSONValue {
        guard let rev = review else { return reviewSessionUnavailable }
        return await rev.dashboard(unlock: unlock)
    }

    func reviewSession(kind: ReviewKind, unlock: CommunityReviewUnlock) async -> JSONValue {
        guard let rev = review else { return reviewSessionUnavailable }
        return await rev.reviewSession(kind: kind, unlock: unlock, now: Date())
    }

    func reviewApply(actionID: UUID, sessionID: UUID, unlock: CommunityReviewUnlock) async -> JSONValue {
        guard let rev = review else { return reviewActionUnavailable }
        return await rev.applyAction(actionID: actionID, sessionID: sessionID, unlock: unlock, now: Date())
    }

    func reviewReverse(actionID: UUID, sessionID: UUID, unlock: CommunityReviewUnlock) async -> JSONValue {
        guard let rev = review else { return reviewActionUnavailable }
        return await rev.reverseAction(actionID: actionID, sessionID: sessionID, unlock: unlock)
    }

    func reviewResolveDuplicate(groupID: UUID, choiceID: UUID, sessionID: UUID,
                                        unlock: CommunityReviewUnlock) async -> JSONValue {
        guard let rev = review else { return reviewActionUnavailable }
        return await rev.resolveDuplicate(groupID: groupID, choiceID: choiceID, sessionID: sessionID,
                                          unlock: unlock, now: Date())
    }

    func reviewComplete(sessionID: UUID, unlock: CommunityReviewUnlock) async -> JSONValue {
        guard let rev = review else { return reviewCompleteUnavailable }
        return await rev.completeSession(sessionID: sessionID, unlock: unlock, now: Date())
    }
}
