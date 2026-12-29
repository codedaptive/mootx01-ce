// ReviewCompletionReceipt.swift
// Review completion receipt (CORE-05), byte-shape-exact from Contracts/community-1.1/contract.json.

import Foundation

/// Durable proof of session completion returned by review_complete.
///
/// sessionID must equal the request sessionID (round-trip invariant checked by tests).
/// summary is a nonempty human-readable description of what was completed.
public struct ReviewCompletionReceipt: Sendable, Equatable, Codable {
    /// The session that was completed. Equal to the request sessionID.
    public let sessionID: UUID
    /// ISO8601 timestamp of when the session was completed.
    public let completedAt: Date
    /// Non-empty summary of the completed session.
    public let summary: String

    public init(sessionID: UUID, completedAt: Date, summary: String) {
        self.sessionID = sessionID
        self.completedAt = completedAt
        self.summary = summary
    }
}
