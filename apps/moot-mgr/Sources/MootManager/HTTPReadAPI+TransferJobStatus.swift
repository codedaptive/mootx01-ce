// HTTPReadAPI+TransferJobStatus.swift
//
// Transfer (MOOT_MGR_SPEC §17, feature 9): `GET /api/lane/transfer/job?jobID=`
// reads one job's state through `moot_community_transfer_job_status`. It
// takes only a job id the latest execute or job read offered, and it is a
// read: a job it finds stays the job offer, any other answer clears it.

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// Read `jobID` from `query`; unless it is non-empty and offered as the
    /// job, 400 `invalid_request` with no lane call. Then answer through
    /// `transferReadResponse`: one call with the id, `TransferJobStatusPayload`,
    /// and the id as the job offer only when the outcome is `status`.
    func transferJobStatusResponse(query: String) async -> HTTPResponse {
        guard let jobID = Self.queryValue("jobID", in: query), !jobID.isEmpty, transferOffers.offers(.job, jobID)
        else { return Self.laneBadRequest("invalid_request") }
        return await transferReadResponse(tool: "job_status", key: .job,
                                          arguments: TransferJobIDArguments(jobID: jobID)) { data in
            TransferJobStatusPayload(jobId: jobID, state: data).map { ($0, $0.outcome == "status" ? [jobID] : []) }
        }
    }
}
