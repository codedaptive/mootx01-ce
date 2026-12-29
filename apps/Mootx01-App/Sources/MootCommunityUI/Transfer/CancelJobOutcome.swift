import Foundation

/// CONTRACT-06: The daemon's response to a cancel-job request.
///
/// Requirement 6: cancellation reports stage at which the job stopped.
/// `alreadyComplete` covers jobs that finished before the cancel reached the
/// daemon — no spurious state mutation must occur in this case.
public enum CancelJobOutcome: Sendable, Equatable {
    /// The daemon cancelled the job and reports the exact stage.
    case cancelled(stage: CancellationStage)
    /// The job ID is unknown to the daemon.
    case notFound
    /// The job completed before the cancel arrived; no mutation occurred.
    case alreadyComplete
    /// The cancel request failed for a system reason.
    case failed(reason: String)
}
