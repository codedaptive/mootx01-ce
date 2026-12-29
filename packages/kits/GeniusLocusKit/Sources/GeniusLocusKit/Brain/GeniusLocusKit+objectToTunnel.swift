// GeniusLocusKit+objectToTunnel.swift
//
// The model-reviewer objection on a proposed `contradicts` tunnel. The review
// ladder, and why no model vote activates an edge: the header of
// GeniusLocusKit+endorseTunnel.swift.
import Foundation
import LocusKit

public extension GeniusLocusKit {
    /// Model-reviewer rejection/objection on a `.proposed` tunnel.
    ///
    /// Records the objection (one per distinct reviewer, idempotent)
    /// and the reviewer identity, then:
    /// - NO model endorsement in the ledger → the proposal WITHDRAWS
    ///   (lifecycle `.withdrawn`) — the AI-rejected path. The objection
    ///   entry is what distinguishes it from a user rejection, so a
    ///   future surface can reopen it; the decline matrix suppresses
    ///   re-proposal at this tier and below, never above.
    /// - a model endorsement EXISTS → the tunnel STAYS `.proposed` and
    ///   the contested bit (15) is set: one model endorsed, another
    ///   objected, and genuine model disagreement is the most
    ///   user-worthy queue position — withdrawing it would hide
    ///   exactly the proposal the user most needs to see.
    ///
    /// - Throws: same contract as `endorseTunnel`.
    @discardableResult
    func objectToTunnel(
        in handle: EstateHandle,
        tunnelID: String,
        reviewerID: String,
        tierLens: ContradictionTier,
        now: Date
    ) async throws -> TunnelObjectionOutcome {
        guard !reviewerID.isEmpty else {
            throw LocusKitError.invalidContent("reviewerID must not be empty")
        }
        let estate = try estate(for: handle)
        guard let tunnel = try await estate.getTunnel(id: tunnelID) else {
            throw LocusKitError.tunnelNotFound(id: tunnelID)
        }
        guard tunnel.lifecycle == .proposed else {
            throw LocusKitError.invalidContent(
                "tunnel \(tunnelID) is \(tunnel.lifecycle) — only a proposed tunnel can be objected to")
        }
        var ledger = try TunnelReviewLedger.parse(tunnel.ext)
        ledger.recordObjection(
            by: reviewerID,
            atISO: TunnelReviewLedger.isoTimestamp(now),
            tier: tierLens.rawValue)
        ledger.recordReview(by: reviewerID)

        let contested = ledger.isContestedEvidence
        let updated: Tunnel
        if contested {
            // Endorsed elsewhere → stays proposed, marked contested.
            updated = tunnel.withContested()
        } else {
            // AI-rejected: withdraw. The ledger's objection entry is
            // the reopenable record.
            updated = tunnel.withLifecycle(.withdrawn)
        }
        do {
            try await estate.stampTunnelReview(
                id: tunnelID,
                operationalBitmap: updated.operationalBitmap,
                ext: ledger.serialized())
        } catch LocusKitError.tunnelNoLongerProposed {
            // Concurrent respondToTunnel moved the lifecycle between our read
            // and this write — the model vote is a no-op; the user's decision prevails.
            GLKLog.kit.info("stale model vote: tunnel \(tunnelID) no longer proposed — objection not applied")
            return TunnelObjectionOutcome(
                tunnelID: tunnelID,
                withdrawn: false,
                contested: false)
        }
        return TunnelObjectionOutcome(
            tunnelID: tunnelID,
            withdrawn: !contested,
            contested: contested)
    }
}
