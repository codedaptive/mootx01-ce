// TransferDestinationPayload.swift
//
// The body of `POST /api/lane/transfer/export-destination`: the action the
// request named and the daemon's `ExportDestinationOutcome`, read from the
// whole `structuredContent` of the call. The action is the value moot-mgr
// sent; it reads no argument back from the reply. Besides `selected` and
// `denied`, the daemon answers `failed{daemon-blocked}` when it has no
// transfer coordinator (mootx01 CommunityContractDispatch.swift,
// `transferUnavailable`), so `failed` reads too.

import Foundation

/// The action and the outcome with its reason. Nil fields, and every outcome
/// field of an envelope-only reply, are not written.
struct TransferDestinationPayload: Encodable, Equatable, Sendable {
    let action: String
    let outcome: String?
    let reason: String?

    /// Nil unless `state` is `{}` (no outcome) or a JSON object whose `outcome`
    /// is `selected`, or `denied` or `failed` with a string reason, filtered.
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
        reason = reply.reason
    }

    /// The outcome fields of a daemon reply; all nil for an envelope-only one.
    private struct Reply: Decodable {
        var outcome: String?
        var reason: String?

        private enum WireKeys: String, CodingKey {
            case outcome, reason
        }

        init() {}

        init(from decoder: any Decoder) throws {
            let container = try decoder.container(keyedBy: WireKeys.self)
            let outcome = try container.decode(String.self, forKey: .outcome)
            self.outcome = outcome
            switch outcome {
            case "selected":
                break
            case "denied", "failed":
                reason = TransferReasonCodes.filter(try container.decode(String.self, forKey: .reason))
            default:
                throw DecodingError.dataCorruptedError(forKey: .outcome, in: container, debugDescription: "unknown outcome")
            }
        }
    }
}
