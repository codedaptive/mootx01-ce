// GraphTopologyEdge.swift
//
// One edge of the `GraphTopology` that `NeuronKit.graphTopology` (TopologyAnalysis.swift) returns.

import CoreFoundation
import Foundation
import OSLog
import SubstrateML

/// A directed edge in the estate topology graph.
/// edgeType "tunnel": explicit LocusKit Tunnel (sourceDrawerId → targetDrawerId),
/// one edge per tunnel input with both endpoints, carrying that input's kind, lifecycle, strength,
/// contested, retired, endorsed and sensitivity.
/// edgeType "kgFact": implicit bond between drawers sharing a KGFact subject.
/// edgeType "lattice": derived classification overlay — drawers sharing a real,
/// non-"000" udcCode, star topology from the earliest-filedAt hub. Not Louvain input.
/// kgFact and lattice edges carry none of the tunnel attributes (all nil).
public struct GraphTopologyEdge: Sendable, Equatable, Codable {
    public let source: String
    public let target: String
    public let edgeType: String
    public let weight: Double
    /// ISO-8601 ingest timestamp. Tunnel edges carry the tunnel's `filedAt`;
    /// kgFact edges are nil — a derived bond aggregates facts filed at
    /// different instants, so there is no honest single ingest instant.
    public let createdTs: String?
    /// ISO-8601 tombstone instant; nil = alive now. Dead tunnel edges keep
    /// their real source/target but are excluded from the community adjacency.
    /// kgFact edges are derived from live facts only, so theirs is always nil.
    public let tombstonedTs: String?
    /// Tunnel kind spelling (supersedes, references, blocks, validates,
    /// contradicts, derivesFrom, covers, elaborates, respondsTo, parent).
    public let kind: String?
    /// Tunnel lifecycle spelling (active, proposed, superseded, withdrawn).
    public let lifecycle: String?
    /// Tunnel strength spelling (weak, normal, strong, loadBearing).
    public let strength: String?
    /// The tunnel's contested, retired and endorsed flags.
    public let contested: Bool?
    public let retired: Bool?
    public let endorsed: Bool?
    /// Tunnel sensitivity tier spelling (normal, elevated, restricted, secret).
    public let sensitivity: String?

    public init(source: String, target: String, edgeType: String, weight: Double,
                createdTs: String?, tombstonedTs: String?,
                kind: String? = nil, lifecycle: String? = nil, strength: String? = nil,
                contested: Bool? = nil, retired: Bool? = nil, endorsed: Bool? = nil,
                sensitivity: String? = nil) {
        self.source = source; self.target = target
        self.edgeType = edgeType; self.weight = weight
        self.createdTs = createdTs
        self.tombstonedTs = tombstonedTs
        self.kind = kind; self.lifecycle = lifecycle; self.strength = strength
        self.contested = contested; self.retired = retired; self.endorsed = endorsed
        self.sensitivity = sensitivity
    }

    /// The tunnel edge for `tunnel`, carrying its attributes.
    static func tunnel(_ tunnel: TopologyTunnelInput, source: String, target: String,
                       createdTs: String, tombstonedTs: String?) -> GraphTopologyEdge {
        GraphTopologyEdge(
            source: source, target: target, edgeType: "tunnel", weight: 1.0,
            createdTs: createdTs, tombstonedTs: tombstonedTs,
            kind: tunnel.kind, lifecycle: tunnel.lifecycle, strength: tunnel.strength,
            contested: tunnel.contested, retired: tunnel.retired, endorsed: tunnel.endorsed,
            sensitivity: tunnel.sensitivity)
    }
}
