// GeniusLocusKit+captureMeetingDecisions.swift
//
// The filing seam for the controlled-decision grammar. The pure
// parser lives in SubstrateML/MeetingDecisionExtractor.swift; this layer
// files each accepted decision as a KGFact so the typed proving lane
// (`conflictProjectionSweep`) can evaluate it against the estate's other
// claims. Two conflicting transcripts reach the proof end-to-end through
// this path.
//
// Filing posture: extracted facts file ACTIVE. The controlled register
// is strict enough that an accepted line IS an assertion (the grammar
// rejected everything hypothetical, quoted, or ambiguous), and the proof
// floor requires both facts active — a pending-state filing would exile
// every extracted decision from the proving lane. What stays PROPOSED is
// the downstream contradicts tunnel (review lifecycle), not the fact itself.
//
// Replay safety: fact ids are deterministic —
// sha256("dcp-meeting-v1|<sourceDrawerID>|<subject>|<predicate>|<object>")
// — and `addKGFact` is a plain insert, so re-extracting the same
// transcript SKIPS already-filed ids instead of erroring or duplicating.

import CryptoKit
import Foundation
import LocusKit
import SubstrateML

public extension GeniusLocusKit {

    /// Parse `transcript` under the v0.1 registry and file each accepted
    /// decision as an ACTIVE KGFact anchored to `sourceDrawerID` (the
    /// transcript's drawer). `now` is the filing instant (fleet
    /// determinism discipline — pass `Date()` at non-test call sites).
    func captureMeetingDecisions(
        in handle: EstateHandle,
        transcript: String,
        sourceDrawerID: String,
        registry: ConflictRuleRegistry = .v01,
        now: Date
    ) async throws -> MeetingDecisionCaptureReport {
        let extraction = MeetingDecisionExtractor.extract(
            transcript: transcript, registry: registry)
        let store = try await ensureKGStore(for: handle, now: now)

        var filed: [String] = []
        var skipped: [String] = []
        var replaces: [String: String] = [:]
        for decision in extraction.decisions {
            let id = Self.meetingDecisionFactID(
                sourceDrawerID: sourceDrawerID,
                subject: decision.entity,
                predicate: decision.dimension,
                object: decision.rawValue)
            if let replacedID = decision.replacesID {
                replaces[id] = replacedID
            }
            if try await store.getKGFact(id: id) != nil {
                skipped.append(id)
                continue
            }
            // Routed through captureKGFact rather than writing the store
            // directly so a decision inherits its transcript drawer's
            // sensitivity and provenance on the same code path every other
            // fact uses — a decision extracted from a Secret transcript is
            // itself Secret. A sourceDrawerID naming no drawer fails here.
            _ = try await captureKGFact(
                handle,
                id: id,
                subject: decision.entity,
                // The rule's canonical dimension spelling, so projection's
                // dimensionKey(predicate) round-trips to the same rule.
                predicate: decision.dimension,
                object: decision.rawValue,
                sourceDrawerID: sourceDrawerID,
                now: now)
            filed.append(id)
        }
        return MeetingDecisionCaptureReport(
            extraction: extraction,
            filedFactIDs: filed,
            skippedExistingIDs: skipped,
            replacesByFactID: replaces)
    }
}
