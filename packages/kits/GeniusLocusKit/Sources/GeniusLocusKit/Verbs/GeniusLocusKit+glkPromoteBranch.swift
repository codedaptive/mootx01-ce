// Over 150 lines: glkPromoteBranch(_:replacing:now:) is one declaration plus the file's required header; splitting its body would be a logic change.
import Foundation
import IntellectusLib
import CryptoKit
import CorpusKit
import EngramLib
import FactExtractionKit
import LocusKit
import PersistenceKit
import SynapseKit
import SubstrateTypes

public extension GeniusLocusKit {
    // MARK: - glkPromoteBranch

    /// Promote a branch into the parent estate, replacing it.
    ///
    /// All drawers in the branch that were added after derivation
    /// (i.e., not in `snapshotIDs`) are re-captured into the parent
    /// estate. The branch status transitions to `.won`.
    ///
    /// - Parameters:
    ///   - branch: The branch to promote. Must be in `.active` status.
    ///   - handle: The parent estate handle to promote into.
    ///   - now: One operation instant forwarded to every promoted capture.
    /// - Throws:
    ///   - `GeniusLocusKitError.branchNotTracked` if `branch` was not
    ///     created by this kit instance.
    ///   - `GeniusLocusKitError.branchNotActive` if `branch` is won, merged,
    ///     or discarded.
    ///   - `GeniusLocusKitError.branchDisqualified` if `branch` carries a
    ///     disqualification marker. The error carries the reason.
    ///   - `GeniusLocusKitError.estateNotOpen` if `handle` is stale.
    ///   - `GeniusLocusKitError.invalidPromotionTarget` if `handle` is not the
    ///     branch's parent estate.
    func glkPromoteBranch(_ branch: any BranchHandle, replacing handle: EstateHandle, now: Date) async throws {
        guard let concreteBranch = branch as? EstateBranch else {
            throw GeniusLocusKitError.branchNotTracked(branchID: branch.branchID)
        }
        // Registry check: reject branches from a different kit instance that
        // pass the type cast but are not tracked by this actor.
        guard branches[concreteBranch.branchID] != nil else {
            throw GeniusLocusKitError.branchNotTracked(branchID: concreteBranch.branchID)
        }
        // Lifecycle guard: the doc contract above requires `.active` status.
        // A DISCARDED branch must not be promoted by a caller holding its id (CognitionKit C-5).
        guard concreteBranch.status == .active else {
            throw GeniusLocusKitError.branchNotActive(
                branchID: concreteBranch.branchID, status: concreteBranch.status)
        }
        // Disqualification guard: an active branch can carry a marker that
        // refuses promotion. The status guard above cannot see it, because a
        // disqualified branch stays `.active`.
        if let reason = concreteBranch.disqualificationReason {
            throw GeniusLocusKitError.branchDisqualified(
                branchID: concreteBranch.branchID, reason: reason)
        }
        // Validate the handle before the E-2 guard: estate(for:) throws
        // .estateNotOpen for a stale handle, surfacing the error before the
        // promotion-target check. The estate itself is not used directly here
        // because capture routes through the GLK mode-aware verb (not estate.capture).
        _ = try estate(for: handle)
        // E-2 guard: the destination must be the branch's parent estate, so
        // promotion cannot silently move content across an estate (and key)
        // boundary.
        try await assertPromotionTarget(concreteBranch, into: handle)

        // Recall all current branch rows and identify those added after
        // derivation (not in snapshotIDs). `.full` hydration is required
        // because the rows are immediately re-captured into the parent estate
        // via `Estate.capture`, which requires non-empty content. Per spec § 7.3,
        // `.structured` returns `content = ""` (no blob reads), so using
        // `.structured` here would fail the capture guard for every promoted row.
        let frame = RecallFrame(
            filterChain: [.unconfirmed],
            hydrationLevel: .full,
            ordering: .byEventTimeDesc
        )
        // The read files at the verb's own `now`, so the whole verb runs at
        // one instant (GENIUSLOCUSKIT_SPEC I-8).
        var branchRows: [Drawer] = []
        for await page in await concreteBranch.branchEstate.recall(frame, now: now) {
            branchRows.append(contentsOf: page.rows)
        }
        let newRows = branchRows.filter { !concreteBranch.snapshotIDs.contains($0.id) }

        // Re-capture each new row into the parent estate. A new ID is
        // minted for each because CaptureFrame has no id field and
        // Estate.store is internal to LocusKit. Content fidelity is
        // preserved; ID correlation is done by content string in tests.
        // mode: .regular routes through the GLK encode pipeline so promoted
        // drawers become BM25/vector searchable via the drain worker — a
        // direct parentEstate.capture() bypass the Corpus feed entirely.
        //
        // Resolve parentNodeId → (wing, room) names once for all new rows. Drawers
        // store no wing or room; both come from the BRANCH estate's node tree, since
        // branch rows point at branch-local nodes, not parent estate nodes.
        //
        // Wing integrity: all security/placement/lifecycle fields
        // are preserved on promotion so non-default-wing rows re-file into
        // the correct wing rather than silently falling back to defaultWing().
        // lineageID is intentionally NOT preserved — see derivation comment.
        let branchNodeIds = Array(Set(newRows.map(\.parentNodeId)))
        let branchNodeNames = try await concreteBranch.branchEstate.resolveNodeNames(parentNodeIds: branchNodeIds)
        for row in newRows {
            let names = branchNodeNames[row.parentNodeId]
            let wingName = names?.wing       // nil → CaptureFrame defaults to defaultWing()
            let roomName = names?.room ?? ""
            let captureFrame = CaptureFrame(
                content: row.content,
                channel: row.captureChannel,
                room: roomName,
                latticeAnchor: LatticeAnchor(
                    udcCode: row.udcCode,
                    udcFacets: row.udcFacets,
                    wikidataQID: row.wikidataQID,
                    wikidataQidsSecondary: row.wikidataQidsSecondary
                ),
                addedBy: row.addedBy,
                embeddingModelID: row.embeddingModelID,
                sensitivity: row.adjectiveSensitivity,
                kind: row.contentKind,
                provenanceChannel: row.channel,
                sourceType: row.sourceType,
                provenanceSensitivity: Sensitivity.failClosed(provenance: row.provenance),
                confirmation: row.confirmation,
                confidence: row.confidence,
                eventTime: row.eventTime,
                // The feature region plus the vault-class bit 30: a copy of a
                // vault drawer stays vault-class (LOCUSKIT_SPEC § bit 30).
                featureFlags: row.captureFeatureFlags,
                exportability: row.exportability,
                wing: wingName
            )
            _ = try await capture(handle, captureFrame, mode: .regular, now: now)
        }

        // Transition the branch to .won, then release its now-redundant row
        // copy (the promoted rows live in the parent estate). The O(1) .won
        // shell stays in the registry.
        concreteBranch.setStatus(.won)
        try await concreteBranch.releaseRows(now: now)
        GLKLog.kit.debug("glkPromoteBranch '\(branch.name, privacy: .public)' → .won (\(newRows.count) rows promoted)")
    }
}
