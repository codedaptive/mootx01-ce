// TopologySnapshotChestGroup.swift
//
// One chest group of the topology snapshot payload (`TopologySnapshotPayload`).

/// A run of at most `topologyChestGroupCapacity` drawers of one chest, built by
/// `TopologyContainment`. It has no name: a chest's stored name starts with
/// its low placement key (R-361), which the wire never shows.
struct TopologySnapshotChestGroup: Codable, Sendable, Equatable {
    /// "<roomId>/<n>", n counting the room's groups from 0 in tree chest order.
    let id: String
    let roomId: String
    /// Drawers in the group that are neither tombstoned nor stamped tombstonedAt.
    let liveDrawerCount: Int
    /// The chest's `isHidden`, the same on every group of the chest.
    let hidden: Bool
}
