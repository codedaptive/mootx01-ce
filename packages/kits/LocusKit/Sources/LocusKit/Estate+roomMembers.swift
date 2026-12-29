import Foundation
import OSLog
import PersistenceKit
import SubstrateTypes

public extension Estate {
    /// The live drawers of one room and its active chests, projected (LOCUSKIT_SPEC.md "Projected room read").
    func roomMembers(wing: String, room: String) async throws -> [RoomMember] {
        try await roomMembers(wing: wing, room: room) { drawerStoreLog.warning("\($0, privacy: .public)") }
    }

    internal func roomMembers(wing: String, room: String, warn: (String) -> Void) async throws -> [RoomMember] {
        guard let roomNode = try await existingRoomNode(wing: wing, room: room) else { return [] }
        let containers = [roomNode.id] + (try await nodeStore.activeChests(roomId: roomNode.id)).map(\.id)
        let parents = LocusID.spellings(containers.map(\.uuidString)).map { TypedValue.text($0) }
        let parent = Column(table: "drawers", name: "parent_node_id")
        let live = StoragePredicate.isNull(Column(table: "drawers", name: "tombstonedAt"))
        let order = [OrderClause(column: Column(table: "drawers", name: "id"), direction: .ascending)]
        var members: [RoomMember] = []
        var totalSkipped = 0
        for chunk in InList.chunks(parents) {
            let (rows, skipped) = try await store.storage.rowStore.querySkipCorrupt(
                table: "drawers",
                where: InList.predicate(column: parent, chunk: chunk, extra: live),
                orderBy: order, limit: nil, offset: nil,
                columns: ["id", "parent_node_id", "adjectiveBitmap"])
            totalSkipped += skipped
            members += rows.map { row in
                let bitmap = DrawerStore.int64(row["adjectiveBitmap"])
                return RoomMember(
                    drawerId: DrawerStore.string(row["id"]),
                    chestId: LocusID.key(DrawerStore.string(row["parent_node_id"])),
                    state: bitmap & 0x3F, tier: (bitmap >> 6) & 0x3F)
            }
        }
        if let warning = Self.roomMembersSkippedWarning(totalSkipped) {
            warn(warning)
        }
        members.sort { DrawerStore.idPrecedesFolded($0.drawerId, $1.drawerId) }
        return members
    }
}
