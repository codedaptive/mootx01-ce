// AutonomicGovernor+TopologySnapshotNodes.swift
//
// The node array of the topology snapshot, built for `topologySnapshotDutyImpl` (AutonomicGovernor+TopologySnapshotImpl.swift).

import LocusKit

extension AutonomicGovernor {
    /// One snapshot node per topology node, carrying its projection, its place
    /// in `containment`, its drawer's trust, state and confidence spellings, and
    /// the count of `facts` whose lowercased `sourceDrawerID` is its lowercased id.
    static func topologySnapshotNodes(
        _ topo: GraphTopology,
        projection: PersistentTopologyProjection,
        drawers: [Drawer],
        facts: [KGFact],
        containment: TopologyContainment
    ) -> [TopologySnapshotNode] {
        let drawersByID = Dictionary(drawers.map { ($0.id, $0) }) { first, _ in first }
        let factCounts = Dictionary(facts.map { ($0.sourceDrawerID.lowercased(), 1) }, uniquingKeysWith: +)
        return topo.nodes.map { n in
            // Every topology node is built from one of `drawers`, so the
            // adjective fallbacks below are never read.
            let drawer = drawersByID[n.id]
            let placed = containment.placements[n.id]
            let projected = projection.nodesByID[n.id]
            return TopologySnapshotNode(
                id: n.id,
                nounType: 0,           // NounType 0 = drawer
                communityId: n.communityId,
                centrality: n.centrality,
                anomaly: false,         // graphTopology does not surface an anomaly signal today, so this is always false
                lastActiveTs: n.lastActiveTs,
                createdTs: n.createdTs,
                tombstonedTs: n.tombstonedTs,
                udcCode: n.udcCode,
                sensitivity: n.sensitivity,
                communityKey: projected?.communityKey,
                foldKey: projected?.foldKey,
                x: projected?.x,
                y: projected?.y,
                z: projected?.z,
                representative: projected?.representative ?? false,
                roomId: placed?.roomId,
                chestGroupId: placed?.chestGroupId,
                trust: TopologyWireSpelling.trust(drawer?.trust ?? .verbatim),
                state: TopologyWireSpelling.state(drawer?.state ?? .active),
                confidence: TopologyWireSpelling.confidence(drawer?.confidence ?? .null),
                factCount: factCounts[n.id.lowercased()] ?? 0)
        }
    }
}
