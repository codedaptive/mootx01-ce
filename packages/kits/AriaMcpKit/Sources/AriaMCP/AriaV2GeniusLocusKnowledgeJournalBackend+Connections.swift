import Foundation
import GeniusLocusKit
import LocusKit

/// Connection search, map and proposals, and the tunnel visibility they share.
extension AriaV2GeniusLocusKnowledgeJournalBackend {
    public func connectionSearch(_ request: AriaV2ConnectionSearchRequest, context: AriaV2MemoryOperationContext) async throws -> [AriaV2KnowledgeTunnel] {
        try validateEstate(request.estateID, context: context)
        var candidates: [Tunnel] = []
        for id in LocusID.spellings(request.memoryID) {
            if request.direction == .outgoing || request.direction == .both {
                candidates += try await kit.activeTunnels(in: handle, from: id)
            }
            if request.direction == .incoming || request.direction == .both {
                candidates += try await kit.activeTunnels(in: handle, to: id)
            }
        }
        let filtered = candidates.filter { tunnel in
            request.relationship == nil || tunnel.label == request.relationship
        }
        var gate = ReadUnderGrantReadGate(handle: handle, context: context)
        return try await visibleTunnels(filtered, context: context, limit: request.limit, gate: &gate)
    }

    public func connectionMap(_ request: AriaV2ConnectionMapRequest, context: AriaV2MemoryOperationContext) async throws -> [AriaV2KnowledgeTunnel] {
        try validateEstate(request.estateID, context: context)
        // The frontier holds every spelling of each endpoint (LocusID.spellings):
        // the tunnel reads match endpoint text exactly, so a hop reaches an edge
        // whichever spelling the estate stored for it.
        var frontier = Set(LocusID.spellings(request.memoryID))
        var visited = frontier
        var collected: [Tunnel] = []
        // One read gate serves every hop, so a drawer whose audit failed stops
        // the walk as an above-ceiling one does, and none is audited twice.
        var gate = ReadUnderGrantReadGate(handle: handle, context: context)
        for _ in 0..<request.depth where !frontier.isEmpty && collected.count < request.limit {
            var next = Set<String>()
            for id in frontier.sorted() {
                collected += try await kit.activeTunnels(in: handle, from: id)
                collected += try await kit.activeTunnels(in: handle, to: id)
            }
            let visible = try await visibleTunnels(collected, context: context, limit: request.limit, gate: &gate)
            for tunnel in visible {
                if let fromID = tunnel.fromID { next.formUnion(LocusID.spellings(fromID)) }
                if let toID = tunnel.toID { next.formUnion(LocusID.spellings(toID)) }
            }
            frontier = next.subtracting(visited)
            visited.formUnion(frontier)
        }
        return try await visibleTunnels(collected, context: context, limit: request.limit, gate: &gate)
    }

    public func connectionProposals(_ request: AriaV2ConnectionProposalsRequest, context: AriaV2MemoryOperationContext) async throws -> [AriaV2KnowledgeTunnel] {
        try validateEstate(request.estateID, context: context)
        let proposed = try await kit.allTunnels(in: handle).filter { $0.tombstonedAt == nil && $0.lifecycle == .proposed }
        var gate = ReadUnderGrantReadGate(handle: handle, context: context)
        return try await visibleTunnels(proposed, context: context, limit: request.limit, lifecycle: .proposed, gate: &gate)
    }

    private func visibleTunnels(
        _ candidates: [Tunnel], context: AriaV2MemoryOperationContext, limit: Int,
        lifecycle: TunnelLifecycle = .active, gate: inout ReadUnderGrantReadGate
    ) async throws -> [AriaV2KnowledgeTunnel] {
        let ceiling = context.maximumSensitivity
        let unique = Dictionary(grouping: candidates, by: \.id).values.compactMap(\.first).sorted { $0.id < $1.id }
        let rows = unique.compactMap { tunnel -> (Tunnel, UUID, UUID?, UUID?)? in
            // Each connection surface reports one lifecycle. Search and map keep
            // the default, active (settled) edges, so an unreviewed proposal
            // filed by dreaming or the contradiction hunt never reads there as
            // a confirmed link; connection proposals asks for `.proposed`.
            guard tunnel.lifecycle == lifecycle,
                  tunnel.adjectiveSensitivity.rawValue <= ceiling.rawValue,
                  let tunnelID = UUID(uuidString: tunnel.id) else { return nil }
            let fromID = tunnel.sourceDrawerId.flatMap(UUID.init(uuidString:))
            let toID = tunnel.targetDrawerId.flatMap(UUID.init(uuidString:))
            guard (tunnel.sourceDrawerId == nil || fromID != nil),
                  (tunnel.targetDrawerId == nil || toID != nil) else { return nil }
            return (tunnel, tunnelID, fromID, toID)
        }
        // Endpoint drawers are read in every spelling (LocusID.spellings) and
        // matched by LocusID.key, so an endpoint spelled unlike its drawer is
        // visible when the drawer is within the ceiling. A non-nil endpoint with
        // no drawer within the ceiling hides the edge; a nil endpoint passes.
        // The rest pass through the read's `gate`: an endpoint whose
        // read-under-grant audit fails hides the edge as an above-ceiling one
        // does. Rows are walked in order up to `limit`, so endpoints are
        // audited only for edges taken before it.
        let endpoints = rows.flatMap { [$0.0.sourceDrawerId, $0.0.targetDrawerId].compactMap { $0 } }
        let drawers = try await kit.getDrawers(in: handle, ids: LocusID.spellings(endpoints), hydrationLevel: .structured)
        let visible = Dictionary(drawers.filter { $0.adjectiveSensitivity.rawValue <= ceiling.rawValue }
            .map { (LocusID.key($0.id), $0) }, uniquingKeysWith: { first, _ in first })
        let writer = ReadUnderGrantWriter(kit: kit, handle: handle, now: context.now())
        var served: [AriaV2KnowledgeTunnel] = []
        for row in rows where served.count < limit {
            guard await endpointsServed(row.0, visible: visible, gate: &gate, writer: writer) else { continue }
            served.append(.init(tunnelID: row.1, fromID: row.2, toID: row.3, kind: row.0.kind.wireString,
                                lifecycle: String(describing: row.0.lifecycle)))
        }
        return served
    }
}
