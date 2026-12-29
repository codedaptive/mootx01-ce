// CommunityReviewCoordinator+ReviewSession.swift
// The moot_community_review_session endpoint: resume or generate the caller's session (CORE-05).

import Foundation
import MootProductIdentity
import OSLog
import AriaMCP
import GeniusLocusKit
import LocusKit
import ServingLib

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "MootCommunityDaemon.Review")

extension CommunityReviewCoordinator {

    // MARK: - Endpoint: moot_community_review_session

    /// Return (or generate) the current review session for the given kind.
    ///
    /// Behaviour:
    ///   - If an in-progress session exists for this kind and the estate's
    ///     drawers are unchanged since it was generated → return it with
    ///     current action states (reversalAvailable updated from durable state).
    ///   - If that session is stale (its rebuilt fingerprint differs from the
    ///     stored sourceEstateState) or its stored generatedAt cannot be read
    ///     → remove it and generate a new session from current estate drawers
    ///     and now, as below.
    ///   - If no session exists or the prior session is completed →
    ///     generate a new session from current estate drawers and now.
    ///   - Estate open failure → blocked{daemon-blocked}.
    ///   - Sidecar write failure → blocked{unexpected-failure} (S-648).
    ///
    /// This endpoint is read-only on the estate; new sessions are persisted
    /// to the sidecar only (no estate mutation).
    ///
    /// The caller's unlock (LOCUSKIT_SPEC § B-8c): the session is built only
    /// from drawers within `unlock` (tier read up, and public when the caller
    /// is exportable-only). A drawer the caller cannot read is never listed,
    /// so it is never offered for resolution. Every review endpoint reads the
    /// estate through the same filter, so the session, its fingerprint and the
    /// action validation agree for one unlock. The drawers the unlock hides
    /// are counted in the outcome's `skippedCount` (R-363), never listed.
    public func reviewSession(kind: ReviewKind, unlock: CommunityReviewUnlock, now: Date) async -> JSONValue {
        let drawers: [Drawer]
        let skippedCount: Int
        do {
            let handle = try await requireHandle()
            let all = try await host.kit.allDrawers(in: handle)
            drawers = all.filter(unlock.admits)
            skippedCount = unlock.hiddenCount(in: all)
        } catch {
            log.error("review_session: estate access failed: \(error, privacy: .public)")
            return ReviewSessionOutcome.blocked(reason: "daemon-blocked").toJSONValue()
        }

        var state = readState()

        // Look for an existing in-progress session for this kind, built under
        // this caller's unlock.
        let kindRaw = kind.rawValue
        let existing = Self.sessions(in: state, for: unlock)
            .first { $0.session.kind == kindRaw && $0.session.completionState == "inProgress" }

        if let (sessionIDStr, persisted) = existing {
            // Return the existing session with current action states injected,
            // unless the drawers changed since it was generated (its actions
            // would all answer staleSession) or its generatedAt cannot be read
            // (it cannot be rebuilt): then it is replaced.
            if let session = buildSessionFromPersisted(
                sessionIDStr: sessionIDStr,
                persisted: persisted,
                kind: kind,
                drawers: drawers
            ), session.sourceEstateState == persisted.sourceEstateState {
                return ReviewSessionOutcome.session(session, skippedCount: skippedCount).toJSONValue()
            }
            state.sessions[Self.sidecarKey(sessionIDStr, unlock)] = nil
        }

        // Generate a new session.
        let appliedSet = Set<String>()   // fresh session: no applied actions yet
        let reversedSet = Set<String>()
        let session = CommunityReviewEngine.generateSession(
            kind: kind,
            drawers: drawers,
            now: now,
            appliedActionIDs: appliedSet,
            reversedActionIDs: reversedSet,
            completionStatus: .inProgress
        )

        // Persist the new session.
        let sessionIDStr = session.id.uuidString.lowercased()
        let newPersisted = PersistedSession(
            kind: kind.rawValue,
            generatedAt: iso8601Encode(now),
            sourceEstateState: session.sourceEstateState,
            appliedActionIDs: [],
            reversedActionIDs: [],
            resolvedGroupIDs: [],
            completionState: "inProgress",
            completedAt: nil,
            completionSummary: nil
        )
        state.sessions[Self.sidecarKey(sessionIDStr, unlock)] = newPersisted
        do {
            try writeState(state)
        } catch {
            return ReviewSessionOutcome.blocked(reason: "unexpected-failure").toJSONValue()
        }

        return ReviewSessionOutcome.session(session, skippedCount: skippedCount).toJSONValue()
    }
}
