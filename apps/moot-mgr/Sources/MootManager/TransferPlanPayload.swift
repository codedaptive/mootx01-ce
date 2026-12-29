// TransferPlanPayload.swift
//
// The body of `POST /api/lane/transfer/import-plan` and `/export-plan`: the
// action the request named and the daemon's `TransferPlanOutcome`, read from
// the whole `structuredContent` of the call. The plan carries counts, a format
// name and a token, never record text (MOOT_MGR_SPEC §17.2).

import Foundation

/// The action and the outcome with the fields it carries. Nil fields, and
/// every outcome field of an envelope-only reply, are not written.
struct TransferPlanPayload: Encodable, Equatable, Sendable {
    let action: String
    let outcome: String?
    let plan: TransferPlanDetailPayload?
    let reason: String?

    /// Nil unless `state` is `{}` (no outcome) or a JSON object whose `outcome`
    /// is `planned` with a plan that reads, or `denied` or `failed` with a
    /// string reason, filtered.
    init?(action: String, state: Data) {
        let reply: Reply
        if LaneEnvelopeState.isEmpty(state) {
            reply = Reply()
        } else {
            guard let decoded = try? JSONDecoder().decode(Reply.self, from: state) else { return nil }
            reply = decoded
        }
        self.action = action
        outcome = reply.outcome
        plan = reply.plan
        reason = reply.reason
    }

    /// The plan tokens an execute route may take: the plan's, when it was
    /// planned and is permitted to run; none otherwise.
    var offeredTokens: Set<String> {
        guard let plan, plan.executionPermitted else { return [] }
        return [plan.planToken]
    }

    /// The outcome fields of a daemon reply; all nil for an envelope-only one.
    private struct Reply: Decodable {
        var outcome: String?
        var plan: TransferPlanDetailPayload?
        var reason: String?

        private enum WireKeys: String, CodingKey {
            case outcome, plan, reason
        }

        init() {}

        init(from decoder: any Decoder) throws {
            let container = try decoder.container(keyedBy: WireKeys.self)
            let outcome = try container.decode(String.self, forKey: .outcome)
            self.outcome = outcome
            switch outcome {
            case "planned":
                plan = try container.decode(TransferPlanDetailPayload.self, forKey: .plan)
            case "denied", "failed":
                reason = TransferReasonCodes.filter(try container.decode(String.self, forKey: .reason))
            default:
                throw DecodingError.dataCorruptedError(forKey: .outcome, in: container, debugDescription: "unknown outcome")
            }
        }
    }
}
