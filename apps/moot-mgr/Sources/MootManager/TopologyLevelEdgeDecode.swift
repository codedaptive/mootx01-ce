// TopologyLevelEdgeDecode.swift: one stored snapshot edge, as the v4 levels read it.

/// The edge fields the v4 levels use. Only `source`, `target` and `edgeType`
/// are required; `createdTs` is not read (the Rust governor writes it as null,
/// the Swift one omits it). The tunnel attributes appear on tunnels only.
struct TopologyLevelEdgeDecode: Decodable, Sendable, Equatable {
    let source: String
    let target: String
    /// "tunnel", "kgFact" or "nmf_bond".
    let edgeType: String
    let weight: Double?
    /// Non-nil when the edge is dissolved; such an edge is on no level.
    let tombstonedTs: String?
    let kind: String?
    let lifecycle: String?
    let strength: String?
    let contested: Bool?
    let retired: Bool?
    let endorsed: Bool?
    let sensitivity: String?

    /// True when the edge is live (no `tombstonedTs`).
    var isLive: Bool { tombstonedTs == nil }
}
