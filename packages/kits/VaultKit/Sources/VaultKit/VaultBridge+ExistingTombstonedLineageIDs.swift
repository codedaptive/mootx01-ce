import Foundation
import MootProductIdentity
import OSLog
import GeniusLocusKit
import LocusKit

// VaultBridge.existingTombstonedLineageIDs, the withdrawn and erased lineages an import must not resurrect.
extension VaultBridge {

    /// The set of lineage IDs the import path must not resurrect: lineages
    /// that have been deliberately deleted (withdrawn, or cluster C erased or
    /// tombstoned), minus any lineage that currently has an active head.
    ///
    /// ## What belongs in the tombstone set
    ///
    /// Only genuinely-removed lineages block re-import. "Withdrawn" (state 18)
    /// is the explicit operator retraction: the user or agent deliberately said
    /// "this note should not resurface." Cluster C (rejected=32, tombstoned=33)
    /// is a legal-compliance hard delete. Neither should be undone by a vault
    /// re-import.
    ///
    /// Cluster B is restricted to `Filter.state(.withdrawn)`. `.usedToBelieve`
    /// would also match superseded (16), decayed (17), and expired (19)
    /// predecessors, which routinely coexist with an active successor. Counting
    /// them as tombstones would block every later content update or sensitivity
    /// raise on a note that had been updated before. Subtracting
    /// `activeLineageIDs` keeps a lineage from being both active and tombstoned.
    ///
    /// - Parameters:
    ///   - now: the caller's instant; the recall runs at it (idle
    ///     cross-encoder release, metric stamps; this internal read writes no
    ///     trace rows) and its filters do not read it. No clock is read inside.
    ///   - activeLineageIDs: the set of lineages with a currently-believed
    ///     active drawer, computed by `existingDrawerState` immediately before
    ///     this call. Used as the subtraction mask.
    func existingTombstonedLineageIDs(
        handle: EstateHandle,
        now: Date,
        activeLineageIDs: Set<UUID>
    ) async throws -> Set<UUID> {
        // Cluster B — withdrawn only (state = 18): explicit operator retraction.
        //
        // NOT .usedToBelieve (all of cluster B): superseded (16) is a normal
        // content-update predecessor, decayed (17) is matrix-confidence decay,
        // expired (19) is TTL expiry — all three can coexist with an active
        // successor and must not block re-import. Only withdrawn (18) means
        // "deliberately removed; do not resurface."
        let withdrawnDrawers = try await kit.recall(
            handle,
            RecallFrame(
                filterChain: [.state(.withdrawn)],
                hydrationLevel: .structured,
                limit: 10_000_000
            ),
            now: now
        )
        // Defence in depth: subtract the active-head set so a lineage is never both
        // active and tombstoned. A withdrawn lineage should have no active head, so
        // this matters only if that assumption is violated.
        let withdrawnIDs = Set(withdrawnDrawers.map(\.lineageID))
            .subtracting(activeLineageIDs)

        // Cluster C: expunged/tombstoned lineages (tombstonedAt != nil,
        // state ≥ 32). Invisible to the recall pipeline. Reached via the
        // GLK passthrough to Estate.allDrawers() — the only scan that
        // includes tombstoned rows. B-1 compliant: VaultKit never imports
        // LocusKit's DrawerStore directly.
        let erasedIDs = try await kit.tombstonedLineageIDs(handle)

        return withdrawnIDs.union(erasedIDs)
    }
}
