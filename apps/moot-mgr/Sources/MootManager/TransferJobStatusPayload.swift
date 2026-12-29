// TransferJobStatusPayload.swift
//
// The body of `GET /api/lane/transfer/job?jobID=`: the job id the request
// named and the daemon's `JobStatusOutcome`, read from the whole
// `structuredContent` of `moot_community_transfer_job_status`. The id is the
// value moot-mgr sent; a `status` reply about another job does not read.

import Foundation

/// The job id, the outcome, the job's state and a failure's reason. Nil
/// fields are not written.
struct TransferJobStatusPayload: Encodable, Equatable, Sendable {
    let jobId: String
    let outcome: String
    let job: TransferJobStatePayload?
    let reason: String?

    /// Nil unless `state` is a JSON object whose `outcome` is `status` (with a
    /// `jobID` equal to `jobId` and a `jobState` that reads), `notFound`, or
    /// `failed` (with a string reason, filtered).
    init?(jobId: String, state: Data) {
        guard let object = try? JSONSerialization.jsonObject(with: state) as? [String: Any],
              let outcome = object["outcome"] as? String
        else { return nil }
        self.jobId = jobId
        self.outcome = outcome
        switch outcome {
        case "status":
            guard object["jobID"] as? String == jobId, let jobState = object["jobState"] as? [String: Any],
                  let data = try? JSONSerialization.data(withJSONObject: jobState),
                  let job = TransferJobStatePayload(jobId: jobId, state: data)
            else { return nil }
            self.job = job
            reason = nil
        case "notFound":
            job = nil
            reason = nil
        case "failed":
            guard let reason = object["reason"] as? String else { return nil }
            job = nil
            self.reason = TransferReasonCodes.filter(reason)
        default:
            return nil
        }
    }
}
