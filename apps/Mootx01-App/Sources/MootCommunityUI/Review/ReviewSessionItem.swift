import Foundation

// MARK: - ReviewSessionItem

/// CONTRACT-04: One item within a review section.
public struct ReviewSessionItem: Sendable, Identifiable, Equatable {
    /// Stable within the session.
    public let id: UUID
    /// Daemon-supplied display subject (not a localization key — estate data).
    public let subject: String
    /// Additional daemon-supplied context. May be empty.
    public let detail: String

    public init(id: UUID, subject: String, detail: String = "") {
        self.id = id
        self.subject = subject
        self.detail = detail
    }
}
