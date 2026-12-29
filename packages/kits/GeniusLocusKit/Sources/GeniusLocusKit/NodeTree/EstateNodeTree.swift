// EstateNodeTree.swift: an estate's wings, rooms and chests with counts.
// Covered by EstateNodeTreeAssemblerTests and EstateNodeTreeTests.

/// An estate's node tree below its root, in pre-order: each wing, then each
/// of its rooms, each room followed by its chests. An estate with no root
/// node gives an empty `rootId` and no nodes.
public struct EstateNodeTree: Sendable, Equatable {
    /// Lowercase id of the estate root node.
    public let rootId: String
    public let nodes: [EstateTreeNode]

    public init(rootId: String, nodes: [EstateTreeNode]) {
        self.rootId = rootId
        self.nodes = nodes
    }
}
