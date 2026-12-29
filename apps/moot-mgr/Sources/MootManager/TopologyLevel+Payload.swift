// TopologyLevel+Payload.swift: one v4 level's payload, built from a stored snapshot.

extension TopologyLevel {
    /// Build this level's payload from `snapshot` (nil: pending).
    ///
    /// - `wings`: every wing (snapshot order) and every wing bridge.
    /// - `wing`: that wing, its rooms (snapshot order) and the bridges among
    ///   them, at most `bridgeLimit` by the bridge order.
    /// - `room`: its wing, the room, its chest groups (snapshot order), its
    ///   drawers (at most `drawerLimit`, `TopologyRoomDrawerCap`) and the live
    ///   edges between those drawers (at most `edgeLimit`, `TopologyEdgeCap`).
    ///
    /// An unknown focus gives every array empty, not pending. A cut sets `truncated`.
    func payload(snapshot: TopologyLevelSnapshot?, estate: String,
                 bridgeLimit: Int = 2_000, drawerLimit: Int = 2_000, edgeLimit: Int = 12_000) -> TopologyLevelPayload {
        var payload = TopologyLevelPayload(level: self, estate: estate, snapshot: snapshot)
        guard let snapshot else { return payload }
        let tallies = TopologyContainerTallies(snapshot: snapshot)
        func wingRow(_ wing: TopologyLevelContainerDecode) -> TopologyWireWing {
            TopologyWireWing(wing, roomCount: snapshot.rooms.filter { $0.wingId == wing.id }.count,
                             tally: tallies.wings[wing.id] ?? .init())
        }
        func roomRow(_ room: TopologyLevelContainerDecode) -> TopologyWireRoom {
            TopologyWireRoom(room, chestGroupCount: snapshot.chestGroups.filter { $0.roomId == room.id }.count,
                             tally: tallies.rooms[room.id] ?? .init())
        }
        switch self {
        case .wings:
            payload.wings = snapshot.wings.map(wingRow)
            payload.wingBridges = TopologyBridges.count(snapshot.edges) {
                tallies.roomOfDrawer[$0].flatMap { tallies.wingOfRoom[$0] }
            }
        case .wing(let focus):
            guard let wing = snapshot.wings.first(where: { $0.id == focus }) else { return payload }
            payload.wings = [wingRow(wing)]
            payload.rooms = snapshot.rooms.filter { $0.wingId == focus }.map(roomRow)
            let bridges = TopologyBridges.count(snapshot.edges) { drawer in
                tallies.roomOfDrawer[drawer].flatMap { tallies.wingOfRoom[$0] == focus ? $0 : nil }
            }
            payload.roomBridges = Array(bridges.prefix(bridgeLimit))
            payload.truncated = bridges.count > bridgeLimit
        case .room(let focus):
            guard let room = snapshot.rooms.first(where: { $0.id == focus }) else { return payload }
            payload.wings = snapshot.wings.filter { $0.id == room.wingId }.prefix(1).map(wingRow)
            payload.rooms = [roomRow(room)]
            payload.chestGroups = snapshot.chestGroups.filter { $0.roomId == focus }.map { TopologyWireChestGroup($0, roomId: focus) }
            let placed = snapshot.nodes.filter { $0.isDrawer && tallies.roomOfDrawer[$0.id] == focus }
            let kept = TopologyRoomDrawerCap.capped(placed, limit: drawerLimit)
            let ids = Set(kept.drawers.map(\.id))
            let live = snapshot.edges.filter { $0.isLive && ids.contains($0.source) && ids.contains($0.target) }
            let edges = TopologyEdgeCap.bounded(live, drawers: kept.drawers, limit: edgeLimit)
            payload.drawers = kept.drawers.map { TopologyWireDrawer($0, roomId: focus) }
            payload.edges = edges.map(TopologyWireEdge.init)
            payload.truncated = kept.truncated || edges.count < live.count
        }
        return payload
    }
}
