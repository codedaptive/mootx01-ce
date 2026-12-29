// ReviewActionOutcomePayload.swift
//
// The body of `POST /api/lane/review/apply`, `/reverse` and
// `/resolve-duplicate`: the request's identity and the daemon's
// `ReviewActionOutcome`, read from the whole `structuredContent` of the call.
// moot-mgr reads no argument back from the reply, so the action and the ids
// are the values it sent.

import Foundation

/// The action and ids as the request named them (lowercased), and the outcome
/// with the fields it carries. Nil fields, and every outcome field of an
/// envelope-only reply, are not written.
struct ReviewActionOutcomePayload: Encodable, Equatable, Sendable {
    let action: String
    let sessionId: String
    let actionId: String?
    let groupId: String?
    let choiceId: String?
    let outcome: String?
    let reason: String?
    let keptMemoryIds: [String]?
    let skippedCount: Int?

    /// Nil unless `state` is `{}` (no outcome) or a JSON object whose `outcome`
    /// is known and carries what it requires: `partiallyApplied` its kept
    /// memory ids (each a UUID) and a skipped count of at least zero;
    /// `conflict`, `refused` and `failed` a string reason, filtered.
    init?(action: String, sessionId: String, actionId: String?, groupId: String?, choiceId: String?, state: Data) {
        let reply: Reply
        if LaneEnvelopeState.isEmpty(state) {
            reply = Reply()
        } else {
            guard let decoded = try? JSONDecoder().decode(Reply.self, from: state) else { return nil }
            reply = decoded
        }
        self.action = action
        self.sessionId = sessionId
        self.actionId = actionId
        self.groupId = groupId
        self.choiceId = choiceId
        outcome = reply.outcome
        reason = reply.reason
        keptMemoryIds = reply.keptMemoryIds
        skippedCount = reply.skippedCount
    }

    /// The outcome fields of a daemon reply; all nil for an envelope-only one.
    private struct Reply: Decodable {
        var outcome: String?
        var reason: String?
        var keptMemoryIds: [String]?
        var skippedCount: Int?

        private enum WireKeys: String, CodingKey {
            case outcome, reason, keptMemoryIDs, skippedCount
        }

        init() {}

        init(from decoder: any Decoder) throws {
            let container = try decoder.container(keyedBy: WireKeys.self)
            let outcome = try container.decode(String.self, forKey: .outcome)
            self.outcome = outcome
            switch outcome {
            case "applied", "alreadyApplied", "staleSession":
                break
            case "partiallyApplied":
                let kept = try container.decode([String].self, forKey: .keptMemoryIDs)
                let skipped = try container.decode(Int.self, forKey: .skippedCount)
                guard kept.allSatisfy({ UUID(uuidString: $0) != nil }), skipped >= 0 else {
                    throw DecodingError.dataCorruptedError(forKey: .keptMemoryIDs, in: container,
                                                           debugDescription: "bad partial outcome")
                }
                keptMemoryIds = kept
                skippedCount = skipped
            case "conflict", "refused", "failed":
                reason = ReviewReasonCodes.filter(try container.decode(String.self, forKey: .reason))
            default:
                throw DecodingError.dataCorruptedError(forKey: .outcome, in: container, debugDescription: "unknown outcome")
            }
        }
    }
}
