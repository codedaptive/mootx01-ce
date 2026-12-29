// HTTPReadAPI+TransferJobCancel.swift
//
// Transfer (MOOT_MGR_SPEC §17, feature 9): `POST /api/lane/transfer/job-cancel`
// cancels a job the latest execute or job read offered, through
// `moot_community_transfer_job_cancel`.

import Foundation
import LoopbackHTTP

extension HTTPReadAPI {
    /// Read `body` as exactly `{"jobID"}` (otherwise 400 `invalid_request`
    /// with no lane call); then answer through `transferWriteResponse`, which
    /// requires the id offered as the job: one call with the id,
    /// `TransferJobCancelPayload`, and the id offered again as the job when the
    /// outcome is `cancelled` or `alreadyComplete`, so its status can be read.
    func transferJobCancelResponse(body: Data) async -> HTTPResponse {
        guard let jobID = LaneStringFieldsBody.strings(body, keys: ["jobID"])?["jobID"]
        else { return Self.laneBadRequest("invalid_request") }
        return await transferWriteResponse(tool: "job_cancel", offered: .job, id: jobID,
                                           arguments: TransferJobIDArguments(jobID: jobID)) { data in
            TransferJobCancelPayload(jobId: jobID, state: data).map {
                ($0, $0.outcome == "cancelled" || $0.outcome == "alreadyComplete" ? [jobID] : [])
            }
        }
    }
}
