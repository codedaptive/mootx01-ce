// CommunityReviewCoordinator+ApplyAction.swift
// The moot_community_review_apply endpoint (CORE-05).

import Foundation
import MootProductIdentity
import OSLog
import AriaMCP
import GeniusLocusKit
import LocusKit
import ServingLib

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "MootCommunityDaemon.Review")

extension CommunityReviewCoordinator {

    // MARK: - Endpoint: moot_community_review_apply

    /// Apply a review action.
    ///
    /// Preconditions (fail-closed, checked in order):
    ///   1. sessionID exists in durable state → else staleSession.
    ///   2. actionID is a valid action for this session → else refused.
    ///   3. actionID not already applied (excl. reversed) → else alreadyApplied.
    ///   4. actionID was applied-then-reversed AND estate changed → conflict.
    ///   5. Current estate fingerprint matches session.sourceEstateState → else staleSession.
    ///   6. Apply: add actionID to appliedActionIDs, persist. A failed write →
    ///      failed(unexpected-failure).
    ///
    /// Zero partial mutation: the sidecar is only written if all checks pass.
    public func applyAction(actionID: UUID, sessionID: UUID, unlock: CommunityReviewUnlock, now: Date) async -> JSONValue {
        let actionIDStr = actionID.uuidString.lowercased()
        let sessionIDStr = sessionID.uuidString.lowercased()

        var state = readState()

        // 1. Session must exist.
        guard var persisted = state.sessions[Self.sidecarKey(sessionIDStr, unlock)] else {
            return ReviewActionOutcome.staleSession.toJSONValue()
        }

        // 2. Validate that the actionID belongs to this session.
        let drawers: [Drawer]
        do {
            let handle = try await requireHandle()
            drawers = try await host.kit.allDrawers(in: handle).filter(unlock.admits)
        } catch {
            log.error("review_apply: estate access failed: \(error, privacy: .public)")
            return ReviewActionOutcome.failed(reason: "unexpected-failure").toJSONValue()
        }

        guard isValidAction(actionID: actionID, sessionID: sessionID, drawers: drawers) else {
            return ReviewActionOutcome.refused(reason: "action-refused").toJSONValue()
        }

        // 3. Check idempotency: already applied and not reversed → alreadyApplied.
        let isApplied = persisted.appliedActionIDs.contains(actionIDStr)
        let isReversed = persisted.reversedActionIDs.contains(actionIDStr)
        if isApplied && !isReversed {
            return ReviewActionOutcome.alreadyApplied.toJSONValue()
        }

        // The current fingerprint uses the engine's activeDrawers filter
        // (non-tombstoned AND not system-origin), as the stored one does.
        let currentFingerprint = CommunityReviewEngine.estateFingerprint(
            activeDrawers: drawers.filter { $0.tombstonedAt == nil && !$0.addedBy.hasPrefix("system:") }
        )

        // 4. Conflict: applied, then reversed, AND the estate changed.
        if isApplied && isReversed {
            if currentFingerprint != persisted.sourceEstateState {
                return ReviewActionOutcome.conflict(reason: "action-conflict").toJSONValue()
            }
            // Estate unchanged — re-apply the reversed action (not a conflict).
            // Remove from reversedActionIDs so it's back in applied state.
            persisted.reversedActionIDs.removeAll { $0 == actionIDStr }
            // Fall through to the apply step below.
        } else {
            // 5. Staleness check (only for first-time apply, not re-apply after reversal).
            if currentFingerprint != persisted.sourceEstateState {
                return ReviewActionOutcome.staleSession.toJSONValue()
            }
        }

        // 6. Apply: mark action as applied.
        if !persisted.appliedActionIDs.contains(actionIDStr) {
            persisted.appliedActionIDs.append(actionIDStr)
        }
        state.sessions[Self.sidecarKey(sessionIDStr, unlock)] = persisted
        do {
            try writeState(state)
        } catch {
            return ReviewActionOutcome.failed(reason: "unexpected-failure").toJSONValue()
        }

        log.debug("review_apply: applied actionID=\(actionIDStr, privacy: .public) sessionID=\(sessionIDStr, privacy: .public)")
        return ReviewActionOutcome.applied.toJSONValue()
    }
}
