// TopologyTunnelInput.swift
//
// One tunnel descriptor `NeuronKit.graphTopology` (TopologyAnalysis.swift) reads.

import CoreFoundation
import Foundation
import OSLog
import SubstrateML

/// One tunnel, reduced to the fields topology analysis reads. Tunnels with
/// either endpoint absent contribute nothing to the graph.
public struct TopologyTunnelInput: Sendable, Equatable {
    public let sourceDrawerId: String?
    public let targetDrawerId: String?
    public let filedAt: Date
    /// nil = live. A dead tunnel appears as an edge with `tombstonedTs` set
    /// but never enters the community adjacency.
    public let tombstonedAt: Date?
    /// Tunnel attributes carried to the tunnel edge unchanged, as wire
    /// spellings (see `GraphTopologyEdge`). They play no part in the math;
    /// nil leaves the edge without the attribute.
    public let kind: String?
    public let lifecycle: String?
    public let strength: String?
    public let contested: Bool?
    public let retired: Bool?
    public let endorsed: Bool?
    public let sensitivity: String?

    public init(sourceDrawerId: String?, targetDrawerId: String?,
                filedAt: Date, tombstonedAt: Date?,
                kind: String? = nil, lifecycle: String? = nil, strength: String? = nil,
                contested: Bool? = nil, retired: Bool? = nil, endorsed: Bool? = nil,
                sensitivity: String? = nil) {
        self.sourceDrawerId = sourceDrawerId; self.targetDrawerId = targetDrawerId
        self.filedAt = filedAt; self.tombstonedAt = tombstonedAt
        self.kind = kind; self.lifecycle = lifecycle; self.strength = strength
        self.contested = contested; self.retired = retired; self.endorsed = endorsed
        self.sensitivity = sensitivity
    }
}
