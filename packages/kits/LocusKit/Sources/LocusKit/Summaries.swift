import Foundation

/// Aggregate count for a single wing — produced by `listWings`.
///
/// Under the node-tree model, wings and rooms are node rows in the `nodes` table.
/// `WingSummary` and `RoomSummary` are produced by
/// `DrawerStore.listWings`/`listRooms`, which resolve node ids and
/// count drawers by `parent_node_id`. Their counts therefore reflect
/// whatever is currently in the store.
public struct WingSummary: Equatable, Hashable, Codable, Sendable {

    /// The wing name, as it appears on drawer rows.
    public let name: String

    /// Number of non-tombstoned drawers in this wing.
    public let drawerCount: Int

    /// Number of distinct room names found inside this wing,
    /// counting only non-tombstoned drawers.
    public let roomCount: Int

    /// Designated initializer.
    public init(name: String, drawerCount: Int, roomCount: Int) {
        self.name = name
        self.drawerCount = drawerCount
        self.roomCount = roomCount
    }
}
