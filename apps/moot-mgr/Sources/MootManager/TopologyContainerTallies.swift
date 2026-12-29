// TopologyContainerTallies.swift: where each drawer of a snapshot sits, and what each wing and room holds.

/// The placement of a snapshot's drawers and the per-container tallies the
/// v4 wing and room rows carry. A drawer is placed in room `roomId` when that
/// room is in the snapshot, whatever its `wingId`; its wing is that room's
/// `wingId` only when that id names a wing of the snapshot, so no tally or
/// bridge ever names an unlisted wing.
struct TopologyContainerTallies: Sendable, Equatable {
    /// What one wing or room holds.
    struct Tally: Sendable, Equatable {
        /// Live tunnel edges with at least one endpoint placed inside.
        var tunnelCount = 0
        /// Live kgFact edges with at least one endpoint placed inside.
        var kgFactCount = 0
        /// The least `createdTs` (byte order) of the drawers placed inside.
        var createdTs: String?
        /// The greatest `lastActiveTs` (byte order) of the drawers placed inside.
        var lastActiveTs: String?
    }

    /// Room id of each placed drawer, by drawer id.
    let roomOfDrawer: [String: String]
    /// Wing id of each room whose `wingId` names a listed wing, by room id.
    let wingOfRoom: [String: String]
    let rooms: [String: Tally]
    let wings: [String: Tally]

    init(snapshot: TopologyLevelSnapshot) {
        let listedWings = Set(snapshot.wings.map(\.id))
        let listedRooms = Set(snapshot.rooms.map(\.id))
        var wingOfRoom: [String: String] = [:]
        for room in snapshot.rooms where wingOfRoom[room.id] == nil {
            if let wing = room.wingId, listedWings.contains(wing) { wingOfRoom[room.id] = wing }
        }
        var roomOfDrawer: [String: String] = [:]
        var rooms: [String: Tally] = [:]
        var wings: [String: Tally] = [:]
        for node in snapshot.nodes where node.isDrawer {
            guard let room = node.roomId, listedRooms.contains(room) else { continue }
            roomOfDrawer[node.id] = room
            rooms[room, default: Tally()].add(drawer: node)
            if let wing = wingOfRoom[room] { wings[wing, default: Tally()].add(drawer: node) }
        }
        for edge in snapshot.edges where edge.isLive {
            let ends = [edge.source, edge.target].compactMap { roomOfDrawer[$0] }
            for room in Set(ends) { rooms[room, default: Tally()].add(edgeType: edge.edgeType) }
            for wing in Set(ends.compactMap { wingOfRoom[$0] }) { wings[wing, default: Tally()].add(edgeType: edge.edgeType) }
        }
        self.roomOfDrawer = roomOfDrawer
        self.wingOfRoom = wingOfRoom
        self.rooms = rooms
        self.wings = wings
    }
}

private extension TopologyContainerTallies.Tally {
    mutating func add(drawer: TopologyLevelNodeDecode) {
        if let created = drawer.createdTs,
           createdTs.map({ created.utf8.lexicographicallyPrecedes($0.utf8) }) ?? true {
            createdTs = created
        }
        if let active = drawer.lastActiveTs,
           lastActiveTs.map({ $0.utf8.lexicographicallyPrecedes(active.utf8) }) ?? true {
            lastActiveTs = active
        }
    }

    mutating func add(edgeType: String) {
        switch edgeType {
        case "tunnel": tunnelCount += 1
        case "kgFact": kgFactCount += 1
        default: break
        }
    }
}
