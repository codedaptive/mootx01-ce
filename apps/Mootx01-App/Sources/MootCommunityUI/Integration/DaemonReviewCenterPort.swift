import Foundation
import MootCommunityGateway

public actor DaemonReviewCenterPort: ReviewCenterPort {
    private let callerBox: CommunityFeatureCallerBox

    public init(callerBox: CommunityFeatureCallerBox) {
        self.callerBox = callerBox
    }

    public func loadDashboard() async -> ReviewDashboardState {
        guard let object = await callerBox.call("moot_community_review_dashboard")?.objectValue,
              let modes = object["modes"]?.arrayValue else {
            return ReviewDashboardState(modeStates: blockedModes("daemon-unavailable-or-malformed"))
        }
        var states: [ReviewSessionKind: ReviewModeStatus] = [:]
        for value in modes {
            guard let mode = value.objectValue,
                  let kindRaw = mode["kind"]?.stringValue,
                  let kind = ReviewSessionKind(rawValue: kindRaw),
                  let status = Self.modeStatus(mode) else {
                return ReviewDashboardState(modeStates: blockedModes("malformed-daemon-response"))
            }
            states[kind] = status
        }
        guard Set(states.keys) == Set(ReviewSessionKind.allCases) else {
            return ReviewDashboardState(modeStates: blockedModes("incomplete-daemon-response"))
        }
        return ReviewDashboardState(modeStates: states)
    }

    public func loadSession(kind: ReviewSessionKind) async -> ReviewSessionResult {
        guard let object = await callerBox.call(
            "moot_community_review_session", arguments: ["kind": .string(kind.rawValue)]
        )?.objectValue else { return .blocked(reason: "daemon-unavailable-or-malformed") }
        if object["outcome"]?.stringValue == "blocked" {
            return .blocked(reason: object["reason"]?.stringValue ?? "daemon-refused")
        }
        guard object["outcome"]?.stringValue == "session",
              let skippedCount = int(object["skippedCount"]), skippedCount >= 0,
              let sessionValue = object["session"],
              let session = Self.session(sessionValue, skippedCount: skippedCount) else {
            return .blocked(reason: "malformed-daemon-response")
        }
        guard session.kind == kind else {
            return .blocked(reason: "session-kind-mismatch")
        }
        return .session(session)
    }

    public func applyAction(_ actionID: UUID, in sessionID: UUID) async -> ReviewActionOutcome {
        await actionOutcome("moot_community_review_apply", actionID: actionID, sessionID: sessionID)
    }

    public func reverseAction(_ actionID: UUID, in sessionID: UUID) async -> ReviewActionOutcome {
        await actionOutcome("moot_community_review_reverse", actionID: actionID, sessionID: sessionID)
    }

    public func resolveGroup(
        _ groupID: UUID,
        choiceID: UUID,
        in sessionID: UUID
    ) async -> ReviewActionOutcome {
        guard let object = await callerBox.call("moot_community_review_resolve_duplicate", arguments: [
            "sessionID": .string(sessionID.uuidString),
            "groupID": .string(groupID.uuidString),
            "choiceID": .string(choiceID.uuidString),
        ])?.objectValue else { return .failed("daemon-unavailable-or-malformed") }
        return Self.actionOutcome(object)
    }

    public func completeSession(_ sessionID: UUID) async -> ReviewCompletionResult {
        guard let object = await callerBox.call("moot_community_review_complete", arguments: [
            "sessionID": .string(sessionID.uuidString),
        ])?.objectValue else { return .failed("daemon-unavailable-or-malformed") }
        if object["outcome"]?.stringValue == "completed",
           let receiptValue = object["receipt"],
           let receipt = Self.receipt(receiptValue),
           receipt.sessionID == sessionID {
            return .completed(receipt: receipt)
        }
        if object["outcome"]?.stringValue == "completed" {
            return .failed("session-identity-mismatch")
        }
        return .failed(object["reason"]?.stringValue ?? "malformed-daemon-response")
    }

    private func actionOutcome(
        _ method: String,
        actionID: UUID,
        sessionID: UUID
    ) async -> ReviewActionOutcome {
        guard let object = await callerBox.call(method, arguments: [
            "sessionID": .string(sessionID.uuidString),
            "actionID": .string(actionID.uuidString),
        ])?.objectValue else { return .failed("daemon-unavailable-or-malformed") }
        return Self.actionOutcome(object)
    }

    private func blockedModes(_ reason: String) -> [ReviewSessionKind: ReviewModeStatus] {
        Dictionary(uniqueKeysWithValues: ReviewSessionKind.allCases.map { ($0, .blocked(reason: reason)) })
    }
}
