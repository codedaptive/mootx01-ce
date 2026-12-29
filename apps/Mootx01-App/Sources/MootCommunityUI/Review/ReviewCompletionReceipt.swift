import Foundation

// MARK: - ReviewCompletionReceipt

/// CONTRACT-04: The daemon's official record that a session was completed.
/// Persisted by the daemon; the model only displays it.
public struct ReviewCompletionReceipt: Sendable, Equatable {
    public let sessionID: UUID
    public let completedAt: Date
    /// Daemon-supplied summary of what the session covered.
    public let summary: String

    public init(sessionID: UUID, completedAt: Date, summary: String) {
        self.sessionID = sessionID
        self.completedAt = completedAt
        self.summary = summary
    }
}
