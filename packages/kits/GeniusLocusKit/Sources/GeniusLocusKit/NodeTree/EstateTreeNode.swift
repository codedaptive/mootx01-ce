// EstateTreeNode.swift: one wing, room or chest in `EstateNodeTree`.
// Covered by EstateNodeTreeAssemblerTests and EstateNodeTreeTests.

/// One wing, room or chest of an estate's node tree.
public struct EstateTreeNode: Sendable, Equatable {
    /// Lowercase hyphenated UUID.
    public let id: String
    /// Lowercase id of the parent node; a wing's parent is the estate root.
    public let parentId: String
    /// 1 for a wing, 2 for a room, 3 for a chest.
    public let depth: Int
    public let kind: EstateTreeNodeKind
    /// Live drawers in the node's whole subtree.
    public let liveDrawerCount: Int
    /// True when no live drawer in the subtree is bulk-exportable, so a node
    /// with no live drawer is hidden too.
    public let isHidden: Bool
    /// The node's display name; nil when hidden, and always nil for a chest,
    /// whose stored name is its placement key (R-361).
    public let displayName: String?
    /// The drawers filed directly on a room; nil for wings and chests, and
    /// for a room with no drawer filed directly on it.
    public let directDrawers: EstateTreeDrawerGroup?

    public init(
        id: String,
        parentId: String,
        depth: Int,
        kind: EstateTreeNodeKind,
        liveDrawerCount: Int,
        isHidden: Bool,
        displayName: String?,
        directDrawers: EstateTreeDrawerGroup?
    ) {
        self.id = id
        self.parentId = parentId
        self.depth = depth
        self.kind = kind
        self.liveDrawerCount = liveDrawerCount
        self.isHidden = isHidden
        self.displayName = displayName
        self.directDrawers = directDrawers
    }
}
