// ReviewCompleteOutcomePayload.swift
//
// The body of `POST /api/lane/review/complete`: the session id the request
// named and the daemon's `ReviewCompleteOutcome`, read from the whole
// `structuredContent` of `moot_community_review_complete`. moot-mgr reads no
// argument back from the reply, so the session id is the value it sent.

import Foundation

/// `complete`, the session id (lowercased), and the outcome with the field it
/// carries. Nil fields, and every outcome field of an envelope-only reply, are
/// not written.
struct ReviewCompleteOutcomePayload: Encodable, Equatable, Sendable {
    let action: String
    let sessionId: String
    let outcome: String?
    let reason: String?
    let receipt: ReviewReceiptPayload?

    /// Nil unless `state` is `{}` (no outcome) or a JSON object whose `outcome`
    /// is `completed` with a receipt that reads, or `refused` or `failed` with
    /// a string reason, filtered.
    init?(sessionId: String, state: Data) {
        let reply: Reply
        if LaneEnvelopeState.isEmpty(state) {
            reply = Reply()
        } else {
            guard let decoded = try? JSONDecoder().decode(Reply.self, from: state) else { return nil }
            reply = decoded
        }
        action = "complete"
        self.sessionId = sessionId
        outcome = reply.outcome
        reason = reply.reason
        receipt = reply.receipt
    }

    /// The outcome fields of a daemon reply; all nil for an envelope-only one.
    private struct Reply: Decodable {
        var outcome: String?
        var reason: String?
        var receipt: ReviewReceiptPayload?

        private enum WireKeys: String, CodingKey {
            case outcome, reason, receipt
        }

        init() {}

        init(from decoder: any Decoder) throws {
            let container = try decoder.container(keyedBy: WireKeys.self)
            let outcome = try container.decode(String.self, forKey: .outcome)
            self.outcome = outcome
            switch outcome {
            case "completed":
                receipt = try container.decode(ReviewReceiptPayload.self, forKey: .receipt)
            case "refused", "failed":
                reason = ReviewReasonCodes.filter(try container.decode(String.self, forKey: .reason))
            default:
                throw DecodingError.dataCorruptedError(forKey: .outcome, in: container, debugDescription: "unknown outcome")
            }
        }
    }
}
