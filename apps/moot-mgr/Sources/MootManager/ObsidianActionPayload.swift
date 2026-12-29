// ObsidianActionPayload.swift
//
// The body of `POST /api/lane/obsidian/select-vault`, `/enable`, `/disable`
// and `/retry`: the action the request named and the daemon's outcome, read
// from the whole `structuredContent` of the call. moot-mgr reads no argument
// back from the reply, so the action is the value it sent. A
// selection's `vaultURL` is a path, so it is never read (MOOT_MGR_SPEC §17.5).

import Foundation

/// The action and the outcome with the fields it carries. Nil fields, and
/// every outcome field of an envelope-only reply, are not written.
struct ObsidianActionPayload: Encodable, Equatable, Sendable {
    let action: String
    let outcome: String?
    let displayName: String?
    let reason: String?

    /// The outcomes each action's reply may carry.
    private static let outcomes: [String: Set<String>] = [
        "select-vault": ["selected", "denied"],
        "enable": ["enabled", "refused", "failed"],
        "disable": ["disabledOnly", "disabledAndRemoved", "failed"],
        "retry": ["restarted", "refused", "failed"],
    ]

    /// Nil unless `state` is `{}` (no outcome) or a JSON object whose `outcome`
    /// is one `action` may carry, with what it requires: `selected` a string
    /// display name, `denied`, `refused` and `failed` a string reason, filtered.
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
        displayName = reply.displayName
        reason = reply.reason
    }

    /// The outcome fields of a daemon reply; all nil for an envelope-only one.
    private struct Reply: Decodable {
        var outcome: String?
        var displayName: String?
        var reason: String?

        private enum WireKeys: String, CodingKey {
            case outcome, displayName, reason
        }

        init() {}

        init(from decoder: any Decoder) throws {
            let container = try decoder.container(keyedBy: WireKeys.self)
            let outcome = try container.decode(String.self, forKey: .outcome)
            self.outcome = outcome
            switch outcome {
            case "enabled", "disabledOnly", "disabledAndRemoved", "restarted":
                break
            case "selected":
                displayName = try container.decode(String.self, forKey: .displayName)
            case "denied", "refused", "failed":
                reason = ObsidianReasonCodes.filter(try container.decode(String.self, forKey: .reason))
            default:
                throw DecodingError.dataCorruptedError(forKey: .outcome, in: container, debugDescription: "unknown outcome")
            }
        }
    }
}
