import Foundation
import MootProductIdentity
import OSLog
import GeniusLocusKit
import LocusKit

// VaultBridge.existingDrawerState, the scan that builds the existing-drawer snapshot.
extension VaultBridge {

    /// The lineage IDs and wing set of currently-believed drawers, plus a
    /// map from lineageID → verbatim content for the content-idempotent check.
    ///
    /// `contentByLineage` is keyed by lineageID and stores the
    /// content of the current best-believed drawer for that lineage. When
    /// a lineage has more than one believed row (unusual but possible during
    /// a supersession race), the first one encountered wins — the check is
    /// conservative: if any active content matches the import content, no
    /// supersession is issued.
    ///
    /// Hydration: `.full` is required to populate `drawer.content`; the
    /// `.structured` hydration level reads metadata rows only and leaves
    /// content blank.
    ///
    /// - Parameter now: the caller's instant; the recall runs at it (idle
    ///   cross-encoder release, metric stamps; this internal read writes no
    ///   trace rows) and its filters do not read it. No clock is read inside.
    func existingDrawerState(handle: EstateHandle, now: Date) async throws -> DrawerState {
        // limit: 10_000_000 means "all drawers". Without an explicit limit the scan
        // caps at 50 (GeniusLocusKit `recall`'s default), silently truncating larger
        // estates and misclassifying written versus updated for drawers past the cap.
        // Hydration is .full so drawer.content is populated for the content-idempotent
        // check. The cost is one blob read per drawer, acceptable at import time since
        // the vault is the authoritative source being reconciled.
        //
        // Security: the scan covers ALL active (non-tombstoned) drawers regardless of
        // confirmation state or sensitivity tier. A narrower filter would hide confirmed,
        // restricted, and secret lineages from the collision guard, letting a hostile
        // vault note claim one of those lineage UUIDs with different content. This is an
        // internal integrity guard only: lineage IDs and content hashes are read locally
        // and never leave this function.
        let drawers = try await kit.recall(
            handle,
            RecallFrame(
                filterChain: [
                    .currentlyBelieve,
                    .any([.userConfirmed, .unconfirmed, .automatedConfirmedOnly]),
                    .any([.trustworthy, .requiresConfirmation]),
                    .sensitivityAtMost(.secret),
                ],
                hydrationLevel: .full,
                limit: 10_000_000
            ),
            now: now
        )
        // Resolve display names (wing, room) from the node tree in one batch,
        // since Drawer does not store them.
        let nodeNames = try await kit.resolveNodeNames(
            handle, parentNodeIds: drawers.map(\.parentNodeId))

        var lineageIDs: Set<UUID> = []
        var wings: Set<String> = []
        var contentByLineage: [UUID: String] = [:]
        // stableSourceKeyByLineage: the vault path ("<wing>/<room>/<slug>") that
        // the export would assign to each drawer. Used by the lineage-hijack guard
        // (path-identity discriminator) to distinguish a legitimate round-trip edit
        // (same file, same path) from a hostile note at a different path claiming
        // the victim's moot_id. Computed from the CURRENT estate content and
        // node-tree names — the same inputs the export uses — so this key exactly
        // matches the stableSourceKey a note carries when it returns from an export.
        // First-seen wins (matches the contentByLineage policy above).
        var stableSourceKeyByLineage: [UUID: String] = [:]
        for drawer in drawers {
            lineageIDs.insert(drawer.lineageID)
            if let names = nodeNames[drawer.parentNodeId] {
                wings.insert(names.wing)
                // Compute the vault path the export would use for this drawer so
                // the hijack guard can compare against the incoming note's path.
                if stableSourceKeyByLineage[drawer.lineageID] == nil {
                    let slug = DrawerMapping.slug(from: drawer.content, id: drawer.lineageID)
                    stableSourceKeyByLineage[drawer.lineageID] = "\(names.wing)/\(names.room)/\(slug)"
                }
            }
            // Store the first-seen content for each lineageID. When multiple
            // rows share a lineage (supersession race), any content match
            // prevents an unnecessary supersession — conservative is correct.
            if contentByLineage[drawer.lineageID] == nil {
                contentByLineage[drawer.lineageID] = drawer.content
            }
        }
        return (lineageIDs, wings, contentByLineage, stableSourceKeyByLineage)
    }
}
