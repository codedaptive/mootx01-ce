// GraphTopology.swift
//
// The estate topology snapshot `NeuronKit.graphTopology` (TopologyAnalysis.swift) returns.

import CoreFoundation
import Foundation
import OSLog
import SubstrateML

/// Full topology snapshot for one estate.
public struct GraphTopology: Sendable, Equatable, Codable {
    public let nodes: [GraphTopologyNode]
    public let edges: [GraphTopologyEdge]
    /// Number of distinct Louvain communities detected.
    public let communityCount: Int
    /// Per-community summaries, sorted by size descending then id ascending.
    public let communities: [GraphTopologyCommunity]

    public init(nodes: [GraphTopologyNode], edges: [GraphTopologyEdge], communityCount: Int, communities: [GraphTopologyCommunity]) {
        self.nodes = nodes; self.edges = edges; self.communityCount = communityCount
        self.communities = communities
    }
}
