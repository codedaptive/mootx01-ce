// TransferJobCancelPayload.swift
//
// The body of `POST /api/lane/transfer/job-cancel`: the job id the request
// named and the daemon's `JobCancelOutcome`, read from the whole
// `structuredContent` of the call. moot-mgr reads no argument back from the
// reply, so the id is the value it sent. A
// cancellation's stage is written as `stage` and its counts as `counts`.

import Foundation

/// The action, the job id, and the outcome with the fields it carries. Nil
/// fields, and every outcome field of an envelope-only reply, are not written.
struct TransferJobCancelPayload: Encodable, Equatable, Sendable {
    let action: String
    let jobId: String
    let outcome: String?
    let stage: String?
    let counts: TransferCountsPayload?
    let reason: String?

    /// Nil unless `state` is `{}` (no outcome) or a JSON object whose `outcome`
    /// is `cancelled` with a stage that reads, `notFound`, `alreadyComplete`,
    /// or `failed` with a string reason, filtered.
    init?(jobId: String, state: Data) {
        let reply: Reply
        if LaneEnvelopeState.isEmpty(state) {
            reply = Reply()
        } else {
            guard let decoded = try? JSONDecoder().decode(Reply.self, from: state) else { return nil }
            reply = decoded
        }
        action = "job-cancel"
        self.jobId = jobId
        outcome = reply.outcome
        stage = reply.stage?.stage
        counts = reply.stage?.counts
        reason = reply.reason
    }

    /// The outcome fields of a daemon reply; all nil for an envelope-only one.
    private struct Reply: Decodable {
        var outcome: String?
        var stage: TransferCancellationStageReply?
        var reason: String?

        private enum WireKeys: String, CodingKey {
            case outcome, stage, reason
        }

        init() {}

        init(from decoder: any Decoder) throws {
            let container = try decoder.container(keyedBy: WireKeys.self)
            let outcome = try container.decode(String.self, forKey: .outcome)
            self.outcome = outcome
            switch outcome {
            case "notFound", "alreadyComplete":
                break
            case "cancelled":
                stage = try container.decode(TransferCancellationStageReply.self, forKey: .stage)
            case "failed":
                reason = TransferReasonCodes.filter(try container.decode(String.self, forKey: .reason))
            default:
                throw DecodingError.dataCorruptedError(forKey: .outcome, in: container, debugDescription: "unknown outcome")
            }
        }
    }
}
