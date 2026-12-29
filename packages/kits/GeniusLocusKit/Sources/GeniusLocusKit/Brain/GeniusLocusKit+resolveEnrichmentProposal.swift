import Foundation
import LocusKit
import PersistenceKit

public extension GeniusLocusKit {

    /// Complete an accepted enrichment proposal — the terminal resolution of
    /// the Q-ID-completion workflow.
    ///
    /// When an enrichment proposal (`ProposalKind.enrichment`, filed by the
    /// maintenance daemon for a drawer whose Q-ID deterministic inference
    /// could not resolve) is accepted with a human/agent-supplied Q-ID, this
    /// method completes the resolution in two writes:
    ///
    ///   1. Write the resolved Q-ID into the drawer's lattice anchor
    ///      (`Estate.reanchorAnchor`), preserving the existing MDCC code,
    ///      facets, and `wikidataQidsSecondary` — the "anchor updates" half.
    ///   2. Set the drawer's enrichment-status field (provenance bits 36-41)
    ///      to `qidCompleted` (2), keeping every other provenance bit as this
    ///      call read it (`Estate.mutateProvenance`) — the "provenance bits
    ///      flip" half. The method does not check the current status:
    ///      bits 36-41 are set to `qidCompleted` whatever they held.
    ///
    /// Each write is atomic and audited on its own; the pair is not one
    /// transaction. If the second write fails after the first has committed,
    /// the anchor already carries the Q-ID, the status is left as it was, and
    /// nothing is rolled back.
    ///
    /// On a successful call the drawer's anchor carries the Q-ID and its
    /// enrichment status is terminal `qidCompleted`. The drawer
    /// is not re-picked by `qidPendingDrawers` (it never was, once moved to
    /// `qidProposed`), so the Q-ID-completion pipeline ends here.
    ///
    /// B-1 compliant: both writes route through estate verbs — no SQL, no
    /// direct storage handle access.
    ///
    /// Determinism: `now` is the caller-supplied timestamp; never reads
    /// `Date()` internally per GENIUSLOCUSKIT_SPEC I-8.
    ///
    /// - Parameters:
    ///   - handle: the estate containing the drawer.
    ///   - rowID: the drawer whose enrichment proposal was accepted.
    ///   - wikidataQID: the resolved Q-ID supplied by the proposal acceptor.
    ///   - changedBy: audit provenance — the agent driving the resolution.
    ///   - now: deterministic timestamp.
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if the handle is stale;
    ///   `GeniusLocusKitError.underlyingEstateFailure(reason:)` if the drawer
    ///   is absent. The check runs before either write, so nothing is written.
    func resolveEnrichmentProposal(
        in handle: EstateHandle,
        rowID: RowID,
        wikidataQID: String,
        changedBy: String,
        now: Date
    ) async throws {
        let estate = try estate(for: handle)
        do {
            // Read the drawer's current anchor so the existing MDCC code, facets
            // and secondary Q-IDs are preserved — only the primary Q-ID is being
            // filled in.
            guard let drawer = try await estate.getDrawers(ids: [rowID]).first else {
                throw GeniusLocusKitError.underlyingEstateFailure(
                    reason: "resolveEnrichmentProposal: drawer not found: \(rowID)")
            }
            let resolvedAnchor = LatticeAnchor(
                udcCode: drawer.udcCode,
                udcFacets: drawer.udcFacets,
                wikidataQID: wikidataQID,
                wikidataQidsSecondary: drawer.wikidataQidsSecondary
            )
            // 1. Anchor update — write the resolved Q-ID into the anchor.
            try await estate.reanchorAnchor(
                rowID: rowID,
                toLattice: resolvedAnchor,
                changedBy: changedBy,
                now: now
            )
            // 2. Provenance flip — set bits 36-41 to qidCompleted (2) whatever they
            //    held (proposals normally sit at qidProposed (4)). Preserve all
            //    other provenance bits by masking out bits 36-41 and OR-ing in 2.
            let statusMask: Int64 = 0x3F << 36
            let newProvenance = (drawer.provenance & ~statusMask)
                | (Int64(EnrichmentStatus.qidCompleted.rawValue) << 36)
            try await estate.mutateProvenance(
                rowID: rowID,
                newProvenance: newProvenance,
                changedBy: changedBy,
                reason: "enrichment proposal accepted: Q-ID resolved",
                now: now
            )
        } catch let error as LocusKitError {
            throw remap(verb: "resolveEnrichmentProposal", estateID: handle.estateUUID.uuidString, error: error)
        } catch let error as StorageError {
            throw remap(verb: "resolveEnrichmentProposal", estateID: handle.estateUUID.uuidString, error: error)
        }
    }
}
