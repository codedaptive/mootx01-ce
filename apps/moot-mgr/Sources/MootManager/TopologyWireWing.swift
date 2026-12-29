// TopologyWireWing.swift: one wing row of the v4 topology wire.

/// A wing on the v4 wire. `label` is absent when the wing is hidden (R-354:
/// even if the snapshot carries a name) or has no name; absent keys are
/// omitted, never null.
struct TopologyWireWing: Encodable, Sendable, Equatable {
    let id: String
    let label: String?
    let hidden: Bool
    let roomCount: Int
    /// The snapshot's `liveDrawerCount`.
    let drawerCount: Int
    let tunnelCount: Int
    let kgFactCount: Int
    let createdTs: String?
    let lastActiveTs: String?

    init(_ wing: TopologyLevelContainerDecode, roomCount: Int, tally: TopologyContainerTallies.Tally) {
        id = wing.id
        label = wing.label
        hidden = wing.hidden
        self.roomCount = roomCount
        drawerCount = wing.liveDrawerCount
        tunnelCount = tally.tunnelCount
        kgFactCount = tally.kgFactCount
        createdTs = tally.createdTs
        lastActiveTs = tally.lastActiveTs
    }
}
