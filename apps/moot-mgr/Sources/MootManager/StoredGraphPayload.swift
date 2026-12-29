// StoredGraphPayload.swift
//
// The topology snapshot envelope the autonomic governor stores.


import Foundation

// MARK: - Stored graph snapshot helpers (internal for tests)

/// Decodable envelope for the topology snapshot stored in `topology_snapshots`
/// by the autonomic governor. Only the fields moot-mgr needs to compose into
/// `GraphPayload` are decoded; the `analytics` overlay is sourced locally from
/// the stats store.
///
/// Nodes/edges decode as the shared `GraphNodePayload`/`GraphEdgePayload`
/// wire shapes, so per-entity fields (`createdTs`, `tombstonedTs` — the
/// dissolution timestamp on tombstoned drawers/tunnels, and `udcCode`)
/// pass through unchanged: absent-key-tolerant on decode, explicit
/// JSON null on re-encode. `udcCode` is dictionary-encoded onto the compact
/// `/api/graph` wire by `GraphPayload.init(nodes:edges:...)` (`codes`/
/// `codeIndex`), not re-emitted per-node.
struct StoredGraphPayload: Decodable {
    let nodes: [GraphNodePayload]
    let edges: [GraphEdgePayload]
    let structurePending: Bool
    /// Raw community descriptors written by the governor.
    /// Optional so a snapshot without the field still decodes; nil falls back
    /// to the local count-only rollup.
    let communities: [ARIACommunityDescriptor]?
    let topologyVersion: Int?
    let coordinateFrameVersion: Int?
    let folds: [ARIAFoldDescriptor]?
    let bridges: [GraphBridgePayload]?
    /// ISO-8601 instant the governor produced this snapshot. Optional so
    /// older snapshots without the field still decode.
    let generatedTs: String?
}
