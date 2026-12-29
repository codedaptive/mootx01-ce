// TransferExecutionPayload.swift
//
// The body of `POST /api/lane/transfer/import-execute` and `/export-execute`:
// the action the request named and the daemon's `TransferExecutionOutcome`,
// read from the whole `structuredContent` of the call. A submitted job's id is
// the daemon's `jobID`, written as `jobId`.

import Foundation

/// The action and the outcome with the fields it carries. Nil fields, and
/// every outcome field of an envelope-only reply, are not written.
struct TransferExecutionPayload: Encodable, Equatable, Sendable {
    let action: String
    let outcome: String?
    let jobId: String?
    let reason: String?

    /// Nil unless `state` is `{}` (no outcome) or a JSON object whose `outcome`
    /// is `submitted` with a non-empty string `jobID`, or `denied` or `failed`
    /// with a string reason, filtered.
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
        jobId = reply.jobId
        reason = reply.reason
    }

    /// The outcome fields of a daemon reply; all nil for an envelope-only one.
    private struct Reply: Decodable {
        var outcome: String?
        var jobId: String?
        var reason: String?

        private enum WireKeys: String, CodingKey {
            case outcome, jobID, reason
        }

        init() {}

        init(from decoder: any Decoder) throws {
            let container = try decoder.container(keyedBy: WireKeys.self)
            let outcome = try container.decode(String.self, forKey: .outcome)
            self.outcome = outcome
            switch outcome {
            case "submitted":
                let jobId = try container.decode(String.self, forKey: .jobID)
                guard !jobId.isEmpty else {
                    throw DecodingError.dataCorruptedError(forKey: .jobID, in: container, debugDescription: "empty job id")
                }
                self.jobId = jobId
            case "denied", "failed":
                reason = TransferReasonCodes.filter(try container.decode(String.self, forKey: .reason))
            default:
                throw DecodingError.dataCorruptedError(forKey: .outcome, in: container, debugDescription: "unknown outcome")
            }
        }
    }
}
