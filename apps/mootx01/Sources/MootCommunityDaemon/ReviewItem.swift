// ReviewItem.swift
// One content item of a review section (CORE-05).

import Foundation

/// A single content item in a review section.
///
/// Each item corresponds to one Drawer from the estate. The id is derived
/// deterministically from the drawer id. subject comes from the drawer's
/// subject field (or content preview). detail provides additional context.
public struct ReviewItem: Sendable, Equatable, Codable {
    /// Deterministic UUID derived from the source drawer id and session id.
    public let id: UUID
    /// Non-empty display subject for the item.
    public let subject: String
    /// Optional additional detail (may be empty string per contract).
    public let detail: String

    public init(id: UUID, subject: String, detail: String) {
        self.id = id
        self.subject = subject
        self.detail = detail
    }
}
