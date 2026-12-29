// GraphTopologyNode.swift
//
// One node of the `GraphTopology` that `NeuronKit.graphTopology` (TopologyAnalysis.swift) returns.

import CoreFoundation
import Foundation
import OSLog
import SubstrateML

// MARK: - Output types

/// A node in the estate topology graph, enriched with Louvain community
/// assignment and eigenvalue centrality from the weighted structure graph.
public struct GraphTopologyNode: Sendable, Equatable, Codable {
    public let id: String
    /// Louvain community index — nodes in the same community share dense
    /// intra-community tunnels relative to inter-community connections.
    /// -1 = the "no community" sentinel carried by dead nodes.
    public let communityId: Int
    /// Eigenvalue centrality normalised to [0, 1]. Higher = more connected hub.
    public let centrality: Double
    public let lastActiveTs: String?
    /// ISO-8601 ingest timestamp — the drawer's `filedAt` (ingest clock), so
    /// playback clients can reconstruct the graph as it existed at time t.
    public let createdTs: String?
    /// ISO-8601 tombstone instant; nil = alive now. Dead nodes carry
    /// `communityId: -1` and `centrality: 0.0` and never participate in the
    /// community math — playback shows an entity within [createdTs, tombstonedTs).
    public let tombstonedTs: String?
    /// FDC/UDC classification code of the drawer this node represents (e.g. "657",
    /// "615.85"). Nil when the drawer is unanchored (empty-string udcCode from the
    /// input is normalized here to nil — empty strings never cross this boundary).
    /// Dead nodes (communityId == -1) retain their code: the field is informational
    /// and independent of the node's alive/dead state.
    public let udcCode: String?
    /// The drawer's sensitivity tier spelling from its input, for live and
    /// dead nodes alike; nil when the input carries none.
    public let sensitivity: String?

    public init(id: String, communityId: Int, centrality: Double, lastActiveTs: String?,
                createdTs: String?, tombstonedTs: String?, udcCode: String? = nil,
                sensitivity: String? = nil) {
        self.id = id; self.communityId = communityId
        self.centrality = centrality; self.lastActiveTs = lastActiveTs
        self.createdTs = createdTs
        self.tombstonedTs = tombstonedTs
        self.udcCode = udcCode
        self.sensitivity = sensitivity
    }
}
