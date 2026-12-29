// EstateTreeDrawerGroup.swift: the drawers filed directly on a room.
// Covered by EstateNodeTreeAssemblerTests and EstateNodeTreeTests.

/// The live drawers filed directly on a room rather than in one of its
/// chests. `liveDrawerCount` is the true count, never capped at chest
/// capacity (S-517 item 2); `isHidden` is true when none of those drawers
/// is bulk-exportable.
public struct EstateTreeDrawerGroup: Sendable, Equatable {
    public let liveDrawerCount: Int
    public let isHidden: Bool

    public init(liveDrawerCount: Int, isHidden: Bool) {
        self.liveDrawerCount = liveDrawerCount
        self.isHidden = isHidden
    }
}
