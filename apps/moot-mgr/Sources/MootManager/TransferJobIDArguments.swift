// TransferJobIDArguments.swift
//
// The arguments of `moot_community_transfer_job_status` and
// `moot_community_transfer_job_cancel`, for `GET /api/lane/transfer/job` and
// `POST /api/lane/transfer/job-cancel`. The key is the daemon's spelling.

/// `{"jobID"}`: a job id the latest execute or job status read offered.
struct TransferJobIDArguments: Encodable, Sendable {
    let jobID: String
}
