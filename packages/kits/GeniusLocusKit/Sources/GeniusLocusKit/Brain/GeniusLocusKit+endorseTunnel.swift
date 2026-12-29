// GeniusLocusKit+endorseTunnel.swift
//
// The model-reviewer half of the review ladder
// (Rejected / Proposed / Endorsed / Accepted) on proposed `contradicts`
// tunnels.
//
// A model (AI) reviewer may ENDORSE (`endorseTunnel`) and REJECT
// (`objectToTunnel`). ONLY the user ACCEPTS: there is deliberately NO
// path in this file — or anywhere in GLK — from endorsements to
// lifecycle `.active`. Edge activation stays human-authoritative
// through `Estate.respondToTunnel(accept: true)`; endorsement weight
// feeds REVIEW-QUEUE RANKING ONLY (`ReviewQueueRanking`), and no vote
// total activates anything. That refusal is the design, not an
// omission: the moment votes can activate an edge, a model with a
// systematic blind spot can rewrite the estate's belief graph at
// scale, and the user's authority over "what is true here" is gone.
//
// State carried on the tunnel (LocusKit):
// - bit 14 `isEndorsed` — set on first endorsement; lifecycle stays
//   `.proposed`.
// - bit 15 `isContested` — set when the ext ledger holds BOTH a model
//   endorsement and a model objection (genuine model disagreement —
//   ranked for user attention).
// - `ext` — the `TunnelReviewLedger`: one vote per distinct endorser
//   (idempotent re-endorsement updates its timestamp only), objections
//   with reviewer identity, and `reviewedBy` on every transition.

import Foundation
import LocusKit

public extension GeniusLocusKit {

    /// Model-reviewer endorsement of a `.proposed` tunnel.
    ///
    /// Appends to the ext ledger (one vote per distinct endorser —
    /// idempotent: a repeat endorsement by the same `endorserID`
    /// updates its timestamp only), sets the endorsed bit (14), and
    /// sets the contested bit (15) when the ledger already holds a
    /// model objection. Lifecycle is NOT touched — see the file header
    /// for why endorse can never activate.
    ///
    /// - Parameters:
    ///   - tunnelID: the proposed tunnel under review.
    ///   - endorserID: reviewer identity ("apple-onboard", "claude",
    ///     "dream-adjudicator@1"). The prefix before the first "-" or
    ///     ":" is the model family for the diversity bonus.
    ///   - tierLens: the contradiction tier the reviewer judged under.
    ///   - now: deterministic clock supplied by the caller.
    /// - Throws: `LocusKitError.tunnelNotFound` when absent;
    ///   `LocusKitError.invalidContent` when the tunnel is not
    ///   `.proposed`, the endorser id is empty, or the ext ledger is
    ///   corrupt (fail-loud).
    @discardableResult
    func endorseTunnel(
        in handle: EstateHandle,
        tunnelID: String,
        endorserID: String,
        tierLens: ContradictionTier,
        now: Date
    ) async throws -> TunnelEndorsementOutcome {
        guard !endorserID.isEmpty else {
            throw LocusKitError.invalidContent("endorserID must not be empty")
        }
        let estate = try estate(for: handle)
        guard let tunnel = try await estate.getTunnel(id: tunnelID) else {
            throw LocusKitError.tunnelNotFound(id: tunnelID)
        }
        guard tunnel.lifecycle == .proposed else {
            throw LocusKitError.invalidContent(
                "tunnel \(tunnelID) is \(tunnel.lifecycle) — only a proposed tunnel can be endorsed")
        }
        var ledger = try TunnelReviewLedger.parse(tunnel.ext)
        let newEndorser = ledger.recordEndorsement(
            by: endorserID,
            atISO: TunnelReviewLedger.isoTimestamp(now),
            tier: tierLens.rawValue)
        var updated = tunnel.withEndorsed()
        if ledger.isContestedEvidence {
            updated = updated.withContested()
        }
        do {
            try await estate.stampTunnelReview(
                id: tunnelID,
                operationalBitmap: updated.operationalBitmap,
                ext: ledger.serialized())
        } catch LocusKitError.tunnelNoLongerProposed {
            // Concurrent respondToTunnel moved the lifecycle between our read
            // and this write — the model vote is a no-op; the user's decision prevails.
            GLKLog.kit.info("stale model vote: tunnel \(tunnelID) no longer proposed — endorsement not applied")
            return TunnelEndorsementOutcome(
                tunnelID: tunnelID,
                newEndorser: false,
                distinctEndorsers: 0,
                contested: false)
        }
        return TunnelEndorsementOutcome(
            tunnelID: tunnelID,
            newEndorser: newEndorser,
            distinctEndorsers: ledger.distinctEndorserCount,
            contested: updated.isContested)
    }
}
