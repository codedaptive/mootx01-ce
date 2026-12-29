// TransferSourcePayload.swift
//
// The body of `POST /api/lane/transfer/import-source`: the action the request
// named and the daemon's `SourceSelectionOutcome`, read from the whole
// `structuredContent` of the call. The action is the value moot-mgr sent; it
// reads no argument back from the reply. Only the format's filtered name and
// `recognized` pass through, never record text (MOOT_MGR_SPEC §17.2). Besides
// `selected` and `denied`, the daemon answers `failed{daemon-blocked}` when it
// has no transfer coordinator (mootx01 CommunityContractDispatch.swift,
// `transferUnavailable`), so `failed` reads too.

import Foundation

/// The action and the outcome with the fields it carries. Nil fields, and
/// every outcome field of an envelope-only reply, are not written.
struct TransferSourcePayload: Encodable, Equatable, Sendable {
    let action: String
    let outcome: String?
    let format: String?
    let recognized: Bool?
    let reason: String?

    /// Nil unless `state` is `{}` (no outcome) or a JSON object whose `outcome`
    /// is `selected` with a format, or `denied` or `failed` with a string
    /// reason, filtered.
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
        format = reply.format?.name
        recognized = reply.format?.recognized
        reason = reply.reason
    }

    /// The outcome fields of a daemon reply; all nil for an envelope-only one.
    private struct Reply: Decodable {
        var outcome: String?
        var format: TransferFormatReply?
        var reason: String?

        private enum WireKeys: String, CodingKey {
            case outcome, format, reason
        }

        init() {}

        init(from decoder: any Decoder) throws {
            let container = try decoder.container(keyedBy: WireKeys.self)
            let outcome = try container.decode(String.self, forKey: .outcome)
            self.outcome = outcome
            switch outcome {
            case "selected":
                format = try container.decode(TransferFormatReply.self, forKey: .format)
            case "denied", "failed":
                reason = TransferReasonCodes.filter(try container.decode(String.self, forKey: .reason))
            default:
                throw DecodingError.dataCorruptedError(forKey: .outcome, in: container, debugDescription: "unknown outcome")
            }
        }
    }
}
