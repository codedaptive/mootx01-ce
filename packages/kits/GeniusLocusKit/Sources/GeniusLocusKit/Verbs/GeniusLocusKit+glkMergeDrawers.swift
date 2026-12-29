// Over 150 lines: glkMergeDrawers(_:into:now:) is one declaration plus the file's required header; splitting its body would be a logic change.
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
    // MARK: - glkMergeDrawers

    /// Cherry-pick specific drawers from a branch into the parent estate.
    ///
    /// Only the drawers whose `id` appears in `drawerIDs` are copied
    /// into the parent. Non-selected branch rows are not propagated.
    /// The branch status transitions to `.merged`.
    ///
    /// - Parameters:
    ///   - drawerIDs: Branch-estate IDs of drawers to merge.
    ///   - branch: The source branch.
    ///   - handle: The destination parent estate handle.
    ///   - now: One operation instant forwarded to every merged capture.
    /// - Returns: A `MergeReport` listing merged, skipped, and conflict IDs.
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
    @discardableResult
    func glkMergeDrawers(
        _ drawerIDs: [RowID],
        from branch: any BranchHandle,
        into handle: EstateHandle,
        now: Date
    ) async throws -> MergeReport {
        guard let concreteBranch = branch as? EstateBranch else {
            throw GeniusLocusKitError.branchNotTracked(branchID: branch.branchID)
        }
        // Registry check: reject branches from a different kit instance that
        // pass the type cast but are not tracked by this actor.
        guard branches[concreteBranch.branchID] != nil else {
            throw GeniusLocusKitError.branchNotTracked(branchID: concreteBranch.branchID)
        }
        // Lifecycle guard: same invariant as glkPromoteBranch — terminal
        // branches (won/merged/discarded) are read-only history and cannot
        // cherry-pick content into the parent.
        guard concreteBranch.status == .active else {
            throw GeniusLocusKitError.branchNotActive(
                branchID: concreteBranch.branchID, status: concreteBranch.status)
        }
        // Disqualification guard, same order as glkPromoteBranch: a disqualified
        // branch is still active, so only this check refuses its rows.
        if let reason = concreteBranch.disqualificationReason {
            throw GeniusLocusKitError.branchDisqualified(
                branchID: concreteBranch.branchID, reason: reason)
        }
        // Validate the handle before the E-2 guard: estate(for:) throws
        // .estateNotOpen for a stale handle, surfacing the error before the
        // promotion-target check. The estate itself is not used directly here
        // because capture routes through the GLK mode-aware verb (not estate.capture).
        _ = try estate(for: handle)
        // E-2 guard: cherry-pick merge must target the branch's parent estate,
        // not an arbitrary one.
        try await assertPromotionTarget(concreteBranch, into: handle)

        // Recall all branch rows to find the requested ones. `.full` hydration
        // is required because each selected row is immediately re-captured into
        // the parent estate via `Estate.capture`, which requires non-empty content.
        // Per spec § 7.3, `.structured` returns `content = ""` (no blob reads),
        // so using `.structured` here would fail the capture guard for every
        // cherry-picked row.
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
        let rowsByID = Dictionary(uniqueKeysWithValues: branchRows.map { ($0.id, $0) })

        // Resolve parentNodeId → (wing, room) names once for all branch rows.
        // Drawers store no wing or room; both come from the BRANCH estate's node
        // tree, since branch rows point at branch-local nodes.
        //
        // Wing integrity: all security/placement/lifecycle fields
        // are preserved on merge so non-default-wing rows re-file into the
        // correct wing rather than silently falling back to defaultWing().
        // lineageID is intentionally NOT preserved — see derivation comment.
        let mergeNodeIdSet = Array(Set(branchRows.map(\.parentNodeId)))
        let mergeNodeNames = try await concreteBranch.branchEstate.resolveNodeNames(parentNodeIds: mergeNodeIdSet)

        var merged: [DrawerID] = []
        var skipped: [DrawerID] = []

        for id in drawerIDs {
            guard let row = rowsByID[id] else {
                skipped.append(id)
                continue
            }
            // mode: .regular routes through the GLK encode pipeline so merged
            // drawers become BM25/vector searchable via the drain worker — a
            // direct parentEstate.capture() would bypass the Corpus feed entirely.
            // Wing and room come from the node tree; a nil wing defaults to defaultWing().
            let names = mergeNodeNames[row.parentNodeId]
            let wingName = names?.wing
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
            merged.append(id)
        }

        // Transition the branch to .merged, then release the row copy (the
        // merged rows live in the parent estate now). The O(1) .merged shell
        // stays in the registry.
        concreteBranch.setStatus(.merged)
        try await concreteBranch.releaseRows(now: now)
        GLKLog.kit.debug("glkMergeDrawers '\(branch.name, privacy: .public)' → .merged (\(merged.count) merged, \(skipped.count) skipped)")

        return MergeReport(merged: merged, conflicts: [], skipped: skipped)
    }
}
