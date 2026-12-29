import Foundation

/// Aggregate count for a single room inside a wing — produced
/// by `listRooms`. As with `WingSummary`, this is a computed
/// projection over drawer rows; there is no `rooms` table.
public struct RoomSummary: Equatable, Hashable, Codable, Sendable {

    /// The wing this room belongs to.
    public let wing: String

    /// The room name, as it appears on drawer rows.
    public let name: String

    /// Number of non-tombstoned drawers in this room.
    public let drawerCount: Int

    /// Designated initializer.
    public init(wing: String, name: String, drawerCount: Int) {
        self.wing = wing
        self.name = name
        self.drawerCount = drawerCount
    }
}
