// TopologyWireBridge.swift: one bridge row of the v4 topology wire.

/// `{"source","target","edgeType","edgeCount"}`: the live edges of one type
/// between two containers, `source < target` in byte order.
struct TopologyWireBridge: Encodable, Sendable, Equatable {
    let source: String
    let target: String
    /// "tunnel" or "kgFact".
    let edgeType: String
    let edgeCount: Int
}
