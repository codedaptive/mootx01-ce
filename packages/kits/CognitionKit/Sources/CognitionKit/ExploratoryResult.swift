import Foundation

// MARK: - Result type

/// One recalled drawer from an exploratory walk: the drawer id and its
/// visit count (the number of walk steps that landed there). Ordered by
/// visit count descending (most-visited first) in the recipe output.
public struct ExploratoryResult: Sendable, Equatable {
    /// The drawer's UUID string id (substrate vocabulary; matches `Drawer.id`).
    public let drawerID: String
    /// Number of walk steps that landed on this drawer (visit count).
    public let visitCount: Int

    public init(drawerID: String, visitCount: Int) {
        self.drawerID = drawerID
        self.visitCount = visitCount
    }
}
