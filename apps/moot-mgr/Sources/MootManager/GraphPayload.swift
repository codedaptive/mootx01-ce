// GraphPayload.swift
//
// Codable payload for the moot-mgr loopback HTTP read-API (MOOT_MGR_SPEC §13, Routes).
// Metadata only: no rung/memory content is projected onto a read payload.

import Foundation

// MARK: - GraphPayload (GET /api/graph)

/// The Topology node-link snapshot (MOOT_MGR SPEC §11, GET /api/graph).
///
/// ## Data sources
///
/// **Structure (nodes/edges):** read from the governor's snapshot row in the
/// stats store's `topology_snapshots` table. When no snapshot exists yet,
/// `structurePending` is `true`, `nodes`/`edges` are empty, and `pending`
/// enumerates the gap: a faked node graph is worse than an absent one.
///
/// **Analytic overlay (analytics/communities):** always sourced locally from
/// the ObserverSink stats store (VizGraph signals from SubstrateML), whether or
/// not a structure snapshot exists.
///
/// CONTENT-SAFETY INVARIANT (MOOT_MGR_SPEC §13, HTTP read plane):
/// every field here is metadata only: identifiers, integer enums, float scores,
/// ISO-8601 timestamps. No drawer text, no KGFact predicates, no rung content (MOOT_MGR SPEC §13).
///
/// ## Wire format
///
/// Nodes are encoded as parallel arrays to eliminate per-node key overhead:
///
///   `ids`          — `[String]` UUID per node (one entry per node, in order)
///   `communityId`  — `[Int]` Louvain community id per node
///   `centrality`   — `[Double]` eigenvalue-centrality score per node in [0, 1]
///   `anomaly`      — `[Bool]` anomaly flag per node
///   `createdTs`    — `[String?]` ISO-8601 ingest timestamp or null per node
///   `tombstoned`   — `{indexStr: ts}` SPARSE map (only tombstoned nodes)
///
/// Per-node classification codes are dictionary-encoded because there are only
/// ~10^2 distinct codes against up to 50k nodes:
///
///   `codes`        — `[String]` deduped code dictionary, first-seen order
///                     over the node array
///   `codeIndex`    — `[Int]` index into `codes` per node, parallel to `ids`;
///                     `-1` means the node has no code
///
/// Edges are encoded as compact arrays-of-arrays:
///
///   `edges` — `[[si, ti, w, et, born?, dead?], ...]` where si/ti are
///   indices into `ids`, w is the raw weight, et is the edge-type ordinal,
///   and factual explicit-edge timestamps are offsets from `edgeTimeOrigin`.
///   Derived present-day inference edges retain the original four-field shape.
///
/// The compact layout keeps a 51k-node / 70k-edge fixture under the 5 MB payload
/// ceiling; the per-object form is dominated by UUID strings.
///
/// ## Backwards compatibility
///
/// Per-object snapshots stored by the governor are decoded via
/// `StoredGraphPayload`/`GraphNodePayload`/`GraphEdgePayload` and transformed
/// at response-assembly time — no stored data changes format.
///
/// app.js detects the compact format by checking `Array.isArray(g.ids)`.
public struct GraphPayload: Encodable, Sendable {
    // MARK: - Parallel node arrays (compact wire format)

    /// Node UUIDs — one entry per node, in insertion order. All other parallel
    /// arrays index into this array by position.
    let ids: [String]
    /// Louvain community id per node (matches `communityId` on stored nodes).
    /// Int8Array-able in JS for most real graphs (community count < 128).
    let communityId: [Int]
    /// Eigenvalue-centrality score per node in [0, 1].
    let centrality: [Double]
    /// Anomaly-detection flag per node.
    let anomaly: [Bool]
    /// ISO-8601 ingest timestamp per node (drawer's filedAt), or null when the
    /// daemon did not supply one. Nil entries encode as explicit JSON nulls.
    let createdTs: [String?]
    /// Sparse tombstone map: string(nodeIndex) → ISO-8601 ts.
    /// Only live entries for tombstoned nodes; live nodes are absent.
    /// Saves ~50 bytes per live node vs a full parallel array (most nodes alive).
    let tombstoned: [String: String]

    // MARK: - Dictionary-encoded per-node classification codes

    /// Deduped classification-code dictionary, first-seen order over the node
    /// array. Sized to the distinct-code count (~10^2), not the node count
    /// (up to 50k) — this is what keeps the payload inside the 5 MB ceiling.
    let codes: [String]
    /// Index into `codes` per node, parallel to `ids`. `-1` means the node
    /// carries no code (absent or empty `udcCode`).
    let codeIndex: [Int]
    /// Base64 of little-endian interleaved signed-16 normalized coordinates:
    /// x0,y0,z0,x1,y1,z1,... . Binary Q16 avoids JSON-number overhead.
    let positionQ16: String
    /// Sparse indices of nodes selected for the representative skeleton.
    let representatives: [Int]

    // MARK: - Compact edges

    /// Compact edge array: each element is `[si, ti, w, et]`.
    /// `si`/`ti` are indices into `ids`; `et` is the edge-type ordinal.
    /// See `CompactEdge` for edge-type ordinal mapping.
    let edges: [CompactEdge]
    /// Shared Unix epoch-second origin for CompactEdge temporal suffixes.
    /// Nil when the payload contains no factual edge timestamps.
    let edgeTimeOrigin: Int64?

    // MARK: - Envelope fields

    /// Community legend entries `{id, code, label, size}` (community enrichment). When a
    /// snapshot is available these are governor-produced descriptors enriched
    /// with FDC heading labels, with the dominant classification code passed
    /// through (same content basis as `/api/lattice`, which serves raw codes;
    /// a client may derive community colors from the code digits). On
    /// fallback they are count-only placeholders from the
    /// `community.assignment` VizGraph signal.
    public let communities: [GraphCommunityPayload]
    public let folds: [GraphFoldPayload]
    public let bridges: [GraphBridgePayload]
    public let topologyVersion: Int
    public let coordinateFrameVersion: Int
    public let viewLevel: String
    public let focusKey: String?
    /// Always empty: the full payload carries no activity (live events come over
    /// `/api/events`). `viewLevel` is always "full", `focusKey` nil, `lodTruncated` false.
    public let activityIds: [String]
    public let activityKeys: [String]
    public let totalNodeCount: Int
    public let totalEdgeCount: Int
    public let lodTruncated: Bool
    /// The VizGraph analytic-signal summary sourced from the stats store —
    /// one row per (estate, signal) with the latest value + freshness.
    public let analytics: [GraphAnalyticPayload]
    /// True when the topology snapshot has not yet been produced by the governor
    /// (first duty cycle not complete). A client shows an explicit pending
    /// state rather than an empty graph implying "no graph".
    public let structurePending: Bool
    /// Human-readable reasons structure is pending — the enumerated gap a
    /// client surfaces (never silently empty).
    public let pending: [String]
    /// ISO-8601 instant the governor produced the stored snapshot. Nil when
    /// structurePending is true (no snapshot yet). Encodes as explicit JSON null.
    public let generatedTs: String?
    /// The estate filter echoed back (the `?estate=` query value, or "all" when
    /// unfiltered).
    public let estate: String
    /// ISO-8601 UTC timestamp this response was assembled.
    public let snapshotTs: String
}
