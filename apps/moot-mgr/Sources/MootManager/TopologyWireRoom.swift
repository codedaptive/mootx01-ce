// TopologyWireRoom.swift: one room row of the v4 topology wire.

/// A room on the v4 wire. `label` is absent when the room is hidden (R-354:
/// even if the snapshot carries a name) or has no name; absent keys are
/// omitted, never null. `wingId` is absent when the snapshot's room has none.
struct TopologyWireRoom: Encodable, Sendable, Equatable {
    let id: String
    let wingId: String?
    let label: String?
    let hidden: Bool
    let chestGroupCount: Int
    /// The snapshot's `liveDrawerCount`.
    let drawerCount: Int
    let tunnelCount: Int
    let kgFactCount: Int
    let createdTs: String?
    let lastActiveTs: String?

    init(_ room: TopologyLevelContainerDecode, chestGroupCount: Int, tally: TopologyContainerTallies.Tally) {
        id = room.id
        wingId = room.wingId
        label = room.label
        hidden = room.hidden
        self.chestGroupCount = chestGroupCount
        drawerCount = room.liveDrawerCount
        tunnelCount = tally.tunnelCount
        kgFactCount = tally.kgFactCount
        createdTs = tally.createdTs
        lastActiveTs = tally.lastActiveTs
    }
}
