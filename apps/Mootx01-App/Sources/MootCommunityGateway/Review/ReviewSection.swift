import Foundation

// MARK: - ReviewSection

/// A titled group of items from one or more surfaces.
public struct ReviewSection: Codable, Sendable, Equatable, Identifiable {
    /// Stable slug (e.g. "momentum", "open-work"). Stable across builds — the
    /// view layer may persist per-section UI state against it.
    public let id: String
    /// Localization key (e.g. "review.section.momentum"). Not display prose.
    public let title: String
    /// Ranked items, in the order the surface returned them.
    public let items: [ReviewItem]
    /// Why this section is empty or degraded: substrate wording for refusals,
    /// empty readings and capability gaps, or a `review.notice.*` localization key
    /// for app-authored warnings. Unresolved retire-ready items carry a warning
    /// alongside their rows; fully resolved populated sections carry none.
    /// Empty sections always carry an explanatory notice.
    public let notice: String?

    public init(id: String, title: String, items: [ReviewItem], notice: String? = nil) {
        self.id = id
        self.title = title
        self.items = items
        self.notice = notice
    }
}
