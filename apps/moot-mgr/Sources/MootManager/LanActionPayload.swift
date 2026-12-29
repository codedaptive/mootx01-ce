// LanActionPayload.swift
//
// The body of `POST /api/lane/lan/start`, `/stop` and `/refresh-eligibility`:
// the action the request named and the daemon's outcome, read from the whole
// `structuredContent` of the call. moot-mgr reads no argument back from the
// reply, so the action is the value it sent.

import Foundation

/// The action and the outcome with the fields it carries. Nil fields, and
/// every outcome field of an envelope-only reply, are not written.
struct LanActionPayload: Encodable, Equatable, Sendable {
    let action: String
    let outcome: String?
    let endpoint: String?
    let authentication: String?
    let eligibleCount: Int?
    let ineligibleCount: Int?
    let reason: String?

    /// The outcomes each action's reply may carry.
    private static let outcomes: [String: Set<String>] = [
        "start": ["started", "denied", "failed"],
        "stop": ["stopped", "failed"],
        "refresh-eligibility": ["updated", "refused", "failed"],
    ]

    /// Nil unless `state` is `{}` (no outcome) or a JSON object whose `outcome`
    /// is one `action` may carry, with what it requires: `started` a string
    /// endpoint and a known authentication, `updated` both counts at least
    /// zero, `denied`, `refused` and `failed` a string reason, filtered.
    init?(action: String, state: Data) {
        let reply: Reply
        if LaneEnvelopeState.isEmpty(state) {
            reply = Reply()
        } else {
            guard let decoded = try? JSONDecoder().decode(Reply.self, from: state),
                  let outcome = decoded.outcome, Self.outcomes[action]?.contains(outcome) == true
            else { return nil }
            reply = decoded
        }
        self.action = action
        outcome = reply.outcome
        endpoint = reply.endpoint
        authentication = reply.authentication
        eligibleCount = reply.eligibleCount
        ineligibleCount = reply.ineligibleCount
        reason = reply.reason
    }

    /// The outcome fields of a daemon reply; all nil for an envelope-only one.
    private struct Reply: Decodable {
        var outcome: String?
        var endpoint: String?
        var authentication: String?
        var eligibleCount: Int?
        var ineligibleCount: Int?
        var reason: String?

        private enum WireKeys: String, CodingKey {
            case outcome, endpoint, authentication, eligibleCount, ineligibleCount, reason
        }

        init() {}

        init(from decoder: any Decoder) throws {
            let container = try decoder.container(keyedBy: WireKeys.self)
            let outcome = try container.decode(String.self, forKey: .outcome)
            self.outcome = outcome
            switch outcome {
            case "stopped":
                break
            case "started":
                endpoint = try container.decode(String.self, forKey: .endpoint)
                let authentication = try container.decode(String.self, forKey: .authentication)
                guard ["valid", "expired", "notObtained"].contains(authentication) else {
                    throw DecodingError.dataCorruptedError(forKey: .authentication, in: container,
                                                           debugDescription: "unknown authentication")
                }
                self.authentication = authentication
            case "updated":
                let eligible = try container.decode(Int.self, forKey: .eligibleCount)
                let ineligible = try container.decode(Int.self, forKey: .ineligibleCount)
                guard eligible >= 0, ineligible >= 0 else {
                    throw DecodingError.dataCorruptedError(forKey: .eligibleCount, in: container,
                                                           debugDescription: "negative count")
                }
                eligibleCount = eligible
                ineligibleCount = ineligible
            case "denied", "refused", "failed":
                reason = LanReasonCodes.filter(try container.decode(String.self, forKey: .reason))
            default:
                throw DecodingError.dataCorruptedError(forKey: .outcome, in: container, debugDescription: "unknown outcome")
            }
        }
    }
}
