import Foundation

/// CONTRACT-06 / CONTRACT-08: The daemon's response to a job-status query.
///
/// Requirement 5: identifiable after navigation or reconnect using the same
/// stable job ID. `status` carries the daemon-confirmed `jobID` plus the
/// current `state`, allowing the model to verify identity on reconnect.
/// CONTRACT-08: `notFound` is a bounded typed error — never a raw string.
public enum TransferJobStatusOutcome: Sendable, Equatable {
    /// The daemon returned current state for the queried job.
    case status(jobID: TransferJobID, state: TransferJobState)
    /// The daemon does not recognise this job ID (expired or never existed).
    case notFound
    /// The status query failed for a system reason.
    case failed(reason: String)
}
