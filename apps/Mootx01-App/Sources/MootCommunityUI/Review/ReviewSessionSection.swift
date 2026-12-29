import Foundation

// MARK: - ReviewSessionSection

/// CONTRACT-04: One titled group of items within a session. Ordered by the
/// daemon; the model preserves that order without re-sorting.
public struct ReviewSessionSection: Sendable, Identifiable, Equatable {
    /// Stable within the session.
    public let id: UUID
    /// Daemon-supplied section title (display text, not a localization key).
    public let title: String
    /// Items in the daemon's supplied order.
    public let items: [ReviewSessionItem]

    public init(id: UUID, title: String, items: [ReviewSessionItem]) {
        self.id = id
        self.title = title
        self.items = items
    }
}
