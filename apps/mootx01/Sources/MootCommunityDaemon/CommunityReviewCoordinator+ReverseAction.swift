// CommunityReviewCoordinator+ReverseAction.swift
// The moot_community_review_reverse endpoint (CORE-05).

import Foundation
import MootProductIdentity
import OSLog
import AriaMCP
import GeniusLocusKit
import LocusKit
import ServingLib

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "MootCommunityDaemon.Review")

extension CommunityReviewCoordinator {

    // MARK: - Endpoint: moot_community_review_reverse

    /// Reverse an applied action.
    ///
    /// Preconditions:
    ///   1. sessionID must exist → else refused.
    ///   2. actionID must be valid for the session → else refused.
    ///   3. actionID must be in appliedActionIDs AND NOT in reversedActionIDs → else refused.
    ///   4. Add actionID to reversedActionIDs, retaining it in appliedActionIDs; persist.
    ///      A failed write → failed(unexpected-failure).
    ///
    /// Note: reversalAvailable on ReviewAction reflects this state. Only
    /// actions with isReversible = true support reversal — all daemon-generated
    /// actions have isReversible = true.
    public func reverseAction(actionID: UUID, sessionID: UUID, unlock: CommunityReviewUnlock) async -> JSONValue {
        let actionIDStr = actionID.uuidString.lowercased()
        let sessionIDStr = sessionID.uuidString.lowercased()

        var state = readState()

        // 1. Session must exist.
        guard var persisted = state.sessions[Self.sidecarKey(sessionIDStr, unlock)] else {
            return ReviewActionOutcome.refused(reason: "action-refused").toJSONValue()
        }

        // 2. Validate actionID belongs to this session.
        let drawers: [Drawer]
        do {
            let handle = try await requireHandle()
            drawers = try await host.kit.allDrawers(in: handle).filter(unlock.admits)
        } catch {
            log.error("review_reverse: estate access failed: \(error, privacy: .public)")
            return ReviewActionOutcome.failed(reason: "unexpected-failure").toJSONValue()
        }

        guard isValidAction(actionID: actionID, sessionID: sessionID, drawers: drawers) else {
            return ReviewActionOutcome.refused(reason: "action-refused").toJSONValue()
        }

        // 3. Action must be applied and not yet reversed.
        let isApplied = persisted.appliedActionIDs.contains(actionIDStr)
        let isReversed = persisted.reversedActionIDs.contains(actionIDStr)
        guard isApplied && !isReversed else {
            return ReviewActionOutcome.refused(reason: "action-refused").toJSONValue()
        }

        // 4. Reverse: add to reversedActionIDs while retaining the applied record.
        persisted.reversedActionIDs.append(actionIDStr)
        state.sessions[Self.sidecarKey(sessionIDStr, unlock)] = persisted
        do {
            try writeState(state)
        } catch {
            return ReviewActionOutcome.failed(reason: "unexpected-failure").toJSONValue()
        }

        log.debug("review_reverse: reversed actionID=\(actionIDStr, privacy: .public) sessionID=\(sessionIDStr, privacy: .public)")
        return ReviewActionOutcome.applied.toJSONValue()
    }
}
