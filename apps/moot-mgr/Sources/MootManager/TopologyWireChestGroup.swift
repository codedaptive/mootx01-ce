// TopologyWireChestGroup.swift: one chest group row of the v4 topology wire.

/// A chest group on the v4 wire. It never carries a label.
struct TopologyWireChestGroup: Encodable, Sendable, Equatable {
    let id: String
    let roomId: String
    let hidden: Bool
    /// The snapshot's `liveDrawerCount`.
    let drawerCount: Int

    /// `group` as a chest group of room `roomId`.
    init(_ group: TopologyLevelContainerDecode, roomId: String) {
        id = group.id
        self.roomId = roomId
        hidden = group.hidden
        drawerCount = group.liveDrawerCount
    }
}
