// TopologySnapshotRead.swift
//
// What one read of the stored topology snapshot yields for `GET /api/graph`.

import Foundation

/// The structure part of the graph payload, read from the stored topology
/// snapshot. The default values describe "no snapshot yet": empty structure,
/// `structurePending` true and one pending reason.
struct TopologySnapshotRead {
    var nodes: [GraphNodePayload] = []
    var edges: [GraphEdgePayload] = []
    var folds: [GraphFoldPayload] = []
    var bridges: [GraphBridgePayload] = []
    var topologyVersion = 2
    var coordinateFrameVersion = 0
    var structurePending = true
    var generatedTs: String? = nil
    var pendingReasons: [String] = [
        "topology snapshot not yet available — the autonomic governor has not completed its first duty cycle",
    ]
    /// The snapshot's enriched community descriptors; nil keeps the local
    /// count-only fallback (no snapshot, or a snapshot without the field).
    var communities: [GraphCommunityPayload]? = nil
}
