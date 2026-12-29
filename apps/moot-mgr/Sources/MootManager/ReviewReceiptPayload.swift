// ReviewReceiptPayload.swift
//
// The receipt of a completed review (`ReviewReceipt` in the Community
// contract). The daemon's `sessionID` is read; `sessionId` is written. Every
// other key is dropped.

/// The completed session's id, when it completed, and its summary.
struct ReviewReceiptPayload: Codable, Equatable, Sendable {
    let sessionId: String
    let completedAt: String
    let summary: String

    private enum WireKeys: String, CodingKey {
        case sessionID, completedAt, summary
    }

    init(from decoder: any Decoder) throws {
        let container = try decoder.container(keyedBy: WireKeys.self)
        sessionId = try container.decode(String.self, forKey: .sessionID)
        completedAt = try container.decode(String.self, forKey: .completedAt)
        summary = try container.decode(String.self, forKey: .summary)
    }
}
