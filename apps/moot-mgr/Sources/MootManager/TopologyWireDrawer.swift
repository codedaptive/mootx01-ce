// TopologyWireDrawer.swift: one drawer row of the v4 topology wire.

/// A drawer on the v4 wire, placed in room `roomId`. It never carries a label.
/// Absent keys are omitted, never null.
struct TopologyWireDrawer: Encodable, Sendable, Equatable {
    let id: String
    let roomId: String
    let chestGroupId: String?
    let createdTs: String?
    let lastActiveTs: String?
    /// Absent when the drawer is live.
    let tombstonedTs: String?
    let sensitivity: String?
    let trust: String?
    let state: String?
    let confidence: String?
    let factCount: Int
    /// 0 when the snapshot has none.
    let centrality: Double
    /// 0 when the snapshot has none.
    let communityId: Int
    let representative: Bool
    /// Sent only when `sensitivity` is "normal" or "elevated": an absent or
    /// higher tier withholds the classification (fail closed).
    let udcCode: String?

    init(_ node: TopologyLevelNodeDecode, roomId: String) {
        id = node.id
        self.roomId = roomId
        chestGroupId = node.chestGroupId
        createdTs = node.createdTs
        lastActiveTs = node.lastActiveTs
        tombstonedTs = node.tombstonedTs
        sensitivity = node.sensitivity
        trust = node.trust
        state = node.state
        confidence = node.confidence
        factCount = node.factCount
        centrality = node.centrality ?? 0
        communityId = node.communityId ?? 0
        representative = node.representative
        udcCode = node.sensitivity == "normal" || node.sensitivity == "elevated" ? node.udcCode : nil
    }
}
