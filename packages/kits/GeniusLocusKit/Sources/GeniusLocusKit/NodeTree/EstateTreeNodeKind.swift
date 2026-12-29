// EstateTreeNodeKind.swift: the kind of one node in `EstateNodeTree`.
// Covered by EstateNodeTreeAssemblerTests and EstateNodeTreeTests.

/// The kind of an estate tree node; each kind sits at one depth below the
/// estate root (wing 1, room 2, chest 3).
public enum EstateTreeNodeKind: String, Sendable, Equatable, Codable {
    case wing
    case room
    case chest
}
