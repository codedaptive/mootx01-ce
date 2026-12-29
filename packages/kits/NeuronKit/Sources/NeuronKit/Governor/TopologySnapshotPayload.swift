// TopologySnapshotPayload.swift
//
// The payload the governor's topology snapshot duty (AutonomicGovernor+TopologySnapshot.swift) produces.

import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import OSLog
import SubstrateTypes

/// Full payload produced by the governor's topology-snapshot duty.
///
/// `generatedTs` is the ISO-8601 instant when the governor computed the snapshot.
/// Consumers can use it to display staleness. `structurePending: false` indicates
/// real data. The pending response (no snapshot yet) is served directly as static
/// bytes without decoding — callers should NOT expect `generatedTs` in a pending
/// response.
struct TopologySnapshotPayload: Codable, Sendable {
    let nodes: [TopologySnapshotNode]
    let edges: [TopologySnapshotEdge]
    let structurePending: Bool
    let communities: [TopologySnapshotCommunity]
    let topologyVersion: Int
    let coordinateFrameVersion: Int
    let folds: [TopologySnapshotFold]
    let bridges: [TopologySnapshotBridge]
    /// GLK's estate tree in pre-order (`TopologyContainment`); always encoded, possibly empty.
    let wings: [TopologySnapshotContainer]
    let rooms: [TopologySnapshotContainer]
    let chestGroups: [TopologySnapshotChestGroup]
    /// ISO-8601 UTC timestamp of when the governor produced this snapshot.
    let generatedTs: String
}
