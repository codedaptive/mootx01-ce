// The GeniusLocusKit memory backend's tunnel rows for a depth:full record.

import Foundation
import CognitionKit
import ContextDistillLib
import GeniusLocusKit
import LocusKit
import AriaMCPWire

extension AriaV2GeniusLocusMemoryBackend {
    /// Load active linked tunnels for a drawer, filtered by sensitivity ceiling and
    /// the connection-tools endpoint disclosure rule.
    ///
    /// Uses the kit's `activeTunnels(in:from:)` + `activeTunnels(in:to:)` reads so
    /// the lifecycle filter (`tombstonedAt == nil && lifecycle == .active`) runs at
    /// the SQL layer. Those reads match the endpoint text exactly, so both are asked
    /// once per spelling of the drawer's id (`LocusID.spellings`): a tunnel whose
    /// endpoint is spelled unlike the drawer is still found. Direction and the far
    /// endpoint compare by `LocusID.key`. Cap: 50 rows.
    /// Sensitivity: tunnel must be at or below `ceiling`; a non-nil far endpoint must
    /// resolve to a drawer at or below `ceiling`, else the tunnel is dropped (a failed
    /// endpoint read drops every tunnel with a far drawer). A nil far endpoint
    /// (room-level connection) passes through without a drawer check. Far
    /// endpoints within the ceiling then pass through the get's read `gate`:
    /// a restricted or secret far endpoint is audited before its id appears,
    /// and one whose audit fails, now or as a primary drawer of the same get,
    /// drops the tunnel as an above-ceiling one does.
    func loadTunnels(
        for drawer: Drawer, ceiling: AdjectiveSensitivity, gate: inout ReadUnderGrantReadGate, writer: ReadUnderGrantWriter
    ) async throws -> [AriaV2TunnelRow] {
        let drawerKey = LocusID.key(drawer.id)
        let spellings = LocusID.spellings(drawer.id)
        var fromTunnels: [Tunnel] = []
        var toTunnels: [Tunnel] = []
        for spelling in spellings {
            fromTunnels += try await kit.activeTunnels(in: handle, from: spelling)
        }
        for spelling in spellings {
            toTunnels += try await kit.activeTunnels(in: handle, to: spelling)
        }

        // Deduplicate: a self-referential tunnel appears in both lists.
        var seen = Set<String>()
        var combined: [Tunnel] = []
        for tunnel in fromTunnels + toTunnels {
            guard seen.insert(tunnel.id).inserted else { continue }
            combined.append(tunnel)
        }

        // Sensitivity gate: drop tunnels whose own sensitivity exceeds the ceiling.
        let withinCeiling = combined.filter { $0.adjectiveSensitivity.rawValue <= ceiling.rawValue }

        let capped = Array(withinCeiling.prefix(50))
        guard !capped.isEmpty else { return [] }

        // The far endpoint: the target when the drawer is the source, else the source.
        func farEndpoint(_ tunnel: Tunnel) -> String? {
            let isOutgoing = tunnel.sourceDrawerId.map(LocusID.key) == drawerKey
            return isOutgoing ? tunnel.targetDrawerId : tunnel.sourceDrawerId
        }

        // Resolve far-endpoint drawers in every spelling to apply the
        // connection-tools disclosure rule (see `visibleTunnels` in
        // AriaV2GeniusLocusKnowledgeJournalBackend+Connections.swift), matched by LocusID.key.
        let farIDs: [String] = capped.compactMap(farEndpoint)
        let endpointDrawers = (try? await kit.getDrawers(
            in: handle, ids: LocusID.spellings(farIDs), hydrationLevel: .structured)) ?? []
        let visibleEndpointKeys = Set(await gate.admit(
            endpointDrawers.filter { $0.adjectiveSensitivity.rawValue <= ceiling.rawValue }, write: writer.write)
            .map { LocusID.key($0.id) })

        return capped.compactMap { tunnel -> AriaV2TunnelRow? in
            guard let tunnelID = UUID(uuidString: tunnel.id) else { return nil }
            let farDrawerID = farEndpoint(tunnel)
            // Drop the tunnel unless its far endpoint resolves to a drawer within the ceiling that the gate served.
            if let farID = farDrawerID, !visibleEndpointKeys.contains(LocusID.key(farID)) { return nil }
            let farEndpointID = farDrawerID.flatMap(UUID.init(uuidString:))
            return AriaV2TunnelRow(
                tunnelID: tunnelID,
                kind: tunnel.kind.wireString,
                lifecycle: String(describing: tunnel.lifecycle),
                farEndpointID: farEndpointID)
        }
    }
}
