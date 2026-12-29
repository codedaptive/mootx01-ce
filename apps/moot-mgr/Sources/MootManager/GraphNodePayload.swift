// GraphNodePayload.swift
//
// Codable payload for the moot-mgr loopback HTTP read-API (MOOT_MGR_SPEC §13, Routes).
// Metadata only: no rung/memory content is projected onto a read payload.

import Foundation

/// One graph node (MOOT_MGR SPEC §11). Structural — taken from the governor's stored
/// topology snapshot. The array is empty when no snapshot exists (see
/// `GraphPayload.structurePending`).
public struct GraphNodePayload: Codable, Sendable, Equatable {
    /// Row identifier (UUID string) — an identifier, never content.
    public let id: String
    /// Louvain community id this node belongs to (drives cluster colour).
    public let communityId: Int
    /// Eigenvalue-centrality score in [0, 1]; scales the rendered radius.
    public let centrality: Double
    /// Whether anomaly detection flagged this node as a structural outlier.
    public let anomaly: Bool
    /// ISO-8601 UTC ingest timestamp — the drawer's `filedAt` (ingest clock) — or nil when the daemon did not supply one. The age
    /// axis of any client that draws the full payload.
    public let createdTs: String?
    /// ISO-8601 UTC tombstone timestamp (for the dissolve effect), or nil when the
    /// node is alive now. Tombstoned drawers ARE included in the graph payload
    /// so playback can render entities within [createdTs, tombstonedTs); the
    /// live view hides them. Dead nodes carry the sentinels communityId -1
    /// (no community) and centrality 0.0 — all graph math upstream runs over
    /// live entities only.
    public let tombstonedTs: String?
    /// The node's FDC/UDC classification code (e.g. "657", "615.85"), or nil
    /// when the emitting daemon supplied none. Decoded tolerantly —
    /// `decodeIfPresent` via synthesized Codable, so stored snapshots that lack
    /// the key still decode (absent key → nil). An empty
    /// string is treated the same as absent at the `GraphPayload` dictionary-
    /// encoding boundary (see `GraphPayload.init(nodes:edges:...)`), never as
    /// a real code.
    public let udcCode: String?
    public let communityKey: String?
    public let foldKey: String?
    public let x: Double?
    public let y: Double?
    public let z: Double?
    public let representative: Bool

    private enum CodingKeys: String, CodingKey {
        case id, communityId, centrality, anomaly, createdTs, tombstonedTs, udcCode
        case communityKey, foldKey, x, y, z, representative
    }

    // nounType and lastActiveTs are not emitted on the wire: nounType is omitted
    // because every drawer is type 0 (a reader defaults it to 0), and
    // lastActiveTs is not part of the full payload. Both fields are still decoded via
    // synthesised Codable, so keys present in stored snapshots are ignored.

    public init(
        id: String, communityId: Int,
        centrality: Double, anomaly: Bool,
        createdTs: String?, tombstonedTs: String?,
        udcCode: String? = nil,
        communityKey: String? = nil, foldKey: String? = nil,
        x: Double? = nil, y: Double? = nil, z: Double? = nil,
        representative: Bool = false
    ) {
        self.id = id
        self.communityId = communityId
        self.centrality = centrality
        self.anomaly = anomaly
        self.createdTs = createdTs
        self.tombstonedTs = tombstonedTs
        self.udcCode = udcCode
        self.communityKey = communityKey
        self.foldKey = foldKey
        self.x = x; self.y = y; self.z = z
        self.representative = representative
    }

    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        id = try c.decode(String.self, forKey: .id)
        communityId = try c.decodeIfPresent(Int.self, forKey: .communityId) ?? -1
        centrality = try c.decodeIfPresent(Double.self, forKey: .centrality) ?? 0
        anomaly = try c.decodeIfPresent(Bool.self, forKey: .anomaly) ?? false
        createdTs = try c.decodeIfPresent(String.self, forKey: .createdTs)
        tombstonedTs = try c.decodeIfPresent(String.self, forKey: .tombstonedTs)
        udcCode = try c.decodeIfPresent(String.self, forKey: .udcCode)
        communityKey = try c.decodeIfPresent(String.self, forKey: .communityKey)
        foldKey = try c.decodeIfPresent(String.self, forKey: .foldKey)
        x = try c.decodeIfPresent(Double.self, forKey: .x)
        y = try c.decodeIfPresent(Double.self, forKey: .y)
        z = try c.decodeIfPresent(Double.self, forKey: .z)
        representative = try c.decodeIfPresent(Bool.self, forKey: .representative) ?? false
    }

    /// Custom encode so the nullable timestamps (and `udcCode`) are always
    /// present on the wire as explicit JSON nulls (wire contract). Decoding
    /// stays synthesized, so a daemon that omits `createdTs`, `tombstonedTs`,
    /// or `udcCode` still decodes (nil). nounType and lastActiveTs are omitted
    /// from the encode path. This per-object encode is exercised by tests only —
    /// the live `/api/graph` wire never emits per-node objects; `udcCode` crosses
    /// onto that wire via `GraphPayload`'s `codes`/`codeIndex` dictionary
    /// encoding instead.
    public func encode(to encoder: Encoder) throws {
        var c = encoder.container(keyedBy: CodingKeys.self)
        try c.encode(id, forKey: .id)
        try c.encode(communityId, forKey: .communityId)
        try c.encode(centrality, forKey: .centrality)
        try c.encode(anomaly, forKey: .anomaly)
        try c.encode(createdTs, forKey: .createdTs)          // nil → null
        try c.encode(tombstonedTs, forKey: .tombstonedTs)    // nil → null
        try c.encode(udcCode, forKey: .udcCode)              // nil → null
        try c.encodeIfPresent(communityKey, forKey: .communityKey)
        try c.encodeIfPresent(foldKey, forKey: .foldKey)
        try c.encodeIfPresent(x, forKey: .x)
        try c.encodeIfPresent(y, forKey: .y)
        try c.encodeIfPresent(z, forKey: .z)
        try c.encode(representative, forKey: .representative)
    }
}
