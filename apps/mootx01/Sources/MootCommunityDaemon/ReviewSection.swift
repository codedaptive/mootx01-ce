// ReviewSection.swift
// A named group of review items (CORE-05).

import Foundation

/// A named group of review items within a session.
///
/// Section IDs are derived deterministically from the session id + section title.
/// Item ordering within a section is deterministic (sorted by drawer filedAt desc,
/// newest first, then by drawer id ascending for equal timestamps).
public struct ReviewSection: Sendable, Equatable, Codable {
    /// Deterministic UUID derived from session id + title.
    public let id: UUID
    /// Non-empty section title.
    public let title: String
    /// Items in this section, deterministically ordered.
    public let items: [ReviewItem]

    public init(id: UUID, title: String, items: [ReviewItem]) {
        self.id = id
        self.title = title
        self.items = items
    }
}
