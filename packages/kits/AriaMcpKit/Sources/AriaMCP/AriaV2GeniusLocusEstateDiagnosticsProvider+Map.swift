import AriaMCPWire
import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import ModelRuntimeKit
import NeuronKit
import SubstrateTypes

extension AriaV2GeniusLocusEstateDiagnosticsProvider {
    public func map(context: AriaV2EstateDiagnosticsContext) async throws -> AriaV2EstateMapData {
        try validate(context)
        // The map counts current memories (untombstoned, bulk-exportable, Cluster A):
        // the same drawers `status` counts as memory_count.
        let drawers = try await kit.allDrawers(in: handle).filter {
            $0.tombstonedAt == nil && $0.adjectiveSensitivity.isBulkExportable && $0.state.isClusterA
        }
        let names: [String: (wing: String, room: String)]
        do {
            names = try await kit.resolveNodeNames(handle, parentNodeIds: drawers.map(\.parentNodeId))
        } catch {
            // The cause goes to stderr only (ARIA_MCP_SPEC.md § 6.1); the
            // caller gets the fixed estate-map refusal.
            Logging.stderr.log("[aria-mcp] estate map placement lookup failed: \(String(describing: error))")
            throw AriaV2EstateMapPlacementUnavailable()
        }
        var counts: [String: [String: Int]] = [:]
        for drawer in drawers {
            let location = names[drawer.parentNodeId]
            let wing = location?.wing ?? ""
            let room = location?.room ?? ""
            counts[wing, default: [:]][room, default: 0] += 1
        }
        let wings = counts.keys.sorted().map { wing in
            AriaV2EstateMapWing(
                name: wing,
                rooms: (counts[wing] ?? [:]).keys.sorted().map { room in
                    AriaV2EstateMapRoom(name: room, memoryCount: counts[wing]?[room] ?? 0)
                })
        }
        return AriaV2EstateMapData(estateID: handle.estateUUID, wings: wings)
    }
}
