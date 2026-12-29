import Foundation
import LocusKit
import SubstrateML

public extension GeniusLocusKit {

    /// Mutable dedup state threaded through one proposal pass. A value
    /// type passed `inout` (not captured by a closure) so the pass
    /// satisfies Swift 6 region isolation across the awaits inside
    /// `fileProposal`.
    internal struct ProposalFilingState {
        /// Pairs with a live (active/proposed) claim — pre-existing OR
        /// filed earlier in THIS pass.
        var livePairs: Set<String>
        /// Withdrawn history per pair within the matrix label families.
        let withdrawnByPair: [String: [(tier: UInt8?, label: String)]]
        /// Live-pair + decline-matrix suppressions, all tiers.
        var suppressed: Int
    }

    /// Shared filing step for every tier: decline-matrix check,
    /// endpoint resolution (never file fabricated coordinates), capture
    /// as `.proposed`. Returns the new tunnel id, or nil when the
    /// filing was suppressed or its endpoints could not resolve.
    internal func fileProposal(
        handle: EstateHandle,
        estate: LocusKit.Estate,
        state: inout ProposalFilingState,
        pair: String, a: String, b: String,
        tier: UInt8, renewalKey: String, label: String,
        now: Date
    ) async throws -> String? {
        if state.livePairs.contains(pair) {
            state.suppressed += 1
            return nil
        }
        if Self.declineMatrixSuppresses(
            filingTier: tier, renewalIdentity: renewalKey,
            withdrawnRecords: state.withdrawnByPair[pair] ?? []) {
            state.suppressed += 1
            return nil
        }
        // Endpoint coordinates from the node tree — a pair whose
        // endpoints cannot be resolved is skipped, same posture as the
        // lexical hunter (never file fabricated coordinates).
        let drawers = try await estate.hydrateBodies(ids: [a, b])
        let byID = Dictionary(uniqueKeysWithValues: drawers.map { ($0.id, $0) })
        guard let da = byID[a], let db = byID[b] else { return nil }
        let names = try await estate.resolveNodeNames(
            parentNodeIds: [da.parentNodeId, db.parentNodeId])
        guard let aNames = names[da.parentNodeId],
              let bNames = names[db.parentNodeId] else { return nil }
        let tunnel = try await captureTunnel(handle, TunnelCaptureFrame(
            sourceWing: aNames.wing,
            sourceRoom: aNames.room,
            targetWing: bNames.wing,
            targetRoom: bNames.room,
            label: label,
            addedBy: "conflict-projection",
            sourceDrawerId: a,
            targetDrawerId: b,
            kind: .contradicts,
            originClass: .derived,
            lifecycle: .proposed), now: now)
        // Filing order is tier 1 → 2 → 3, so inserting here also
        // suppresses same-pair filings at the lower tiers of THIS pass
        // — the claim just went on the books.
        state.livePairs.insert(pair)
        return tunnel.id
    }
}
