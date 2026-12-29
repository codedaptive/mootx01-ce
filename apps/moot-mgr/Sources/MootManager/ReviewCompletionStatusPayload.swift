// ReviewCompletionStatusPayload.swift
//
// A review session's completion status (`ReviewCompletionStatus` in the
// Community contract): not started, in progress, or completed with its receipt.

/// `state`, and the receipt when completed (not written otherwise).
struct ReviewCompletionStatusPayload: Codable, Equatable, Sendable {
    let state: String
    let receipt: ReviewReceiptPayload?

    private enum WireKeys: String, CodingKey {
        case state, receipt
    }

    /// Fails unless `state` is `notStarted`, `inProgress`, or `completed` with a
    /// receipt that reads.
    init(from decoder: any Decoder) throws {
        let container = try decoder.container(keyedBy: WireKeys.self)
        state = try container.decode(String.self, forKey: .state)
        switch state {
        case "notStarted", "inProgress":
            receipt = nil
        case "completed":
            receipt = try container.decode(ReviewReceiptPayload.self, forKey: .receipt)
        default:
            throw DecodingError.dataCorruptedError(forKey: .state, in: container, debugDescription: "unknown state")
        }
    }
}
