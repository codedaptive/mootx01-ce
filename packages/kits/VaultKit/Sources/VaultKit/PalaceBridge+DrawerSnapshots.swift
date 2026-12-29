import Foundation
import GeniusLocusKit
import LocusKit

// PalaceBridge's drawer, tombstone and tunnel-signature snapshots of the estate, taken before an import writes.
extension PalaceBridge {

    // MARK: - Snapshot helpers (mirrors VaultBridge private helpers)

    func existingDrawerState(
        handle: EstateHandle,
        now: Date
    ) async throws -> (
        lineageIDs: Set<UUID>,
        wings: Set<String>,
        contentByLineage: [UUID: String],
        drawerIDByLineage: [UUID: String]
    ) {
        let drawers = try await kit.recall(
            handle,
            RecallFrame(
                filterChain: [.unconfirmed],
                hydrationLevel: .full,
                limit: 10_000_000
            ),
            now: now
        )
        let nodeNames = try await kit.resolveNodeNames(
            handle, parentNodeIds: drawers.map(\.parentNodeId))

        var lineageIDs: Set<UUID> = []
        var wings: Set<String> = []
        var contentByLineage: [UUID: String] = [:]
        var drawerIDByLineage: [UUID: String] = [:]
        for drawer in drawers {
            lineageIDs.insert(drawer.lineageID)
            if let resolvedWing = nodeNames[drawer.parentNodeId]?.wing {
                wings.insert(resolvedWing)
            }
            if contentByLineage[drawer.lineageID] == nil {
                contentByLineage[drawer.lineageID] = drawer.content
                drawerIDByLineage[drawer.lineageID] = drawer.id
            }
        }
        return (lineageIDs, wings, contentByLineage, drawerIDByLineage)
    }

    /// The withdrawn and erased lineages an import must not resurrect.
    ///
    /// - Parameter now: the caller's instant for the withdrawn-drawer recall
    ///   frame; no clock is read inside.
    func existingTombstonedLineageIDs(
        handle: EstateHandle,
        now: Date
    ) async throws -> Set<UUID> {
        // Cluster B: withdrawn lineages — visible via usedToBelieve.
        let withdrawnDrawers = try await kit.recall(
            handle,
            RecallFrame(
                filterChain: [.usedToBelieve],
                hydrationLevel: .structured,
                limit: 10_000_000
            ),
            now: now
        )
        let withdrawnIDs = Set(withdrawnDrawers.map(\.lineageID))
        // Cluster C: tombstoned/erased lineages — invisible to recall,
        // reached via the dedicated GLK passthrough.
        let erasedIDs = try await kit.tombstonedLineageIDs(handle)
        return withdrawnIDs.union(erasedIDs)
    }

    func existingTunnelSignatures(
        handle: EstateHandle,
        wings: Set<String>
    ) async throws -> Set<[UInt8]> {
        var signatures: Set<[UInt8]> = []
        for wing in wings {
            let tunnels = try await kit.recallTunnels(handle, wing: wing)
            for tunnel in tunnels where tunnel.kind == .references {
                signatures.insert(Array(DrawerMapping.tunnelSignature(
                    sourceWing: tunnel.sourceWing,
                    sourceRoom: tunnel.sourceRoom,
                    targetRoom: tunnel.targetRoom,
                    label: tunnel.label,
                    kind: tunnel.kind
                ).utf8))
            }
        }
        return signatures
    }
}
