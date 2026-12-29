// TopologyWireEdge.swift: one drawer-to-drawer edge row of the v4 topology wire.

/// A live edge on the v4 wire, its words as the snapshot spells them. The
/// tunnel attributes are present on tunnels only; absent keys are omitted.
struct TopologyWireEdge: Encodable, Sendable, Equatable {
    let source: String
    let target: String
    let edgeType: String
    /// 0 when the snapshot has none.
    let weight: Double
    let kind: String?
    let lifecycle: String?
    let strength: String?
    let contested: Bool?
    let retired: Bool?
    let endorsed: Bool?
    let sensitivity: String?

    init(_ edge: TopologyLevelEdgeDecode) {
        source = edge.source
        target = edge.target
        edgeType = edge.edgeType
        weight = edge.weight ?? 0
        kind = edge.kind
        lifecycle = edge.lifecycle
        strength = edge.strength
        contested = edge.contested
        retired = edge.retired
        endorsed = edge.endorsed
        sensitivity = edge.sensitivity
    }
}
