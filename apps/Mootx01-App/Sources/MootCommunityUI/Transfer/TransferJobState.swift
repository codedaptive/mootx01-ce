import Foundation

/// CONTRACT-06 / Job vocabulary: six typed job states.
///
/// Requirement 5: running jobs show progress (`.running`).
/// Requirement 6: cancellation reports stage (`.cancelled`).
/// Requirement 7: completion shows counts and receipt (`.completed`).
/// Requirement 8: `.failed` with partial counts must NOT be rendered
/// as complete success — all five count fields must be surfaced.
///
/// `.waiting` covers daemon-side interruption, retry-pending, or throttle
/// states — structurally distinct from `.queued` (not yet started) and
/// `.running` (actively processing). The model never collapses two daemon
/// states into one display state.
public enum TransferJobState: Sendable, Equatable {
    /// Submitted to the daemon; not yet started.
    case queued
    /// Actively processing. `progress` is daemon-supplied; nil when the daemon
    /// has not yet emitted record counts for this pass.
    case running(progress: TransferProgress?)
    /// Temporarily paused or waiting for a daemon condition (e.g. rate limit,
    /// retry backoff, or dependency). `reason` is the daemon's explanation.
    case waiting(reason: String)
    /// The job finished. All five count fields in `counts` must be surfaced;
    /// `receipt` is the daemon's stable completion receipt (CONTRACT-08).
    case completed(counts: TransferCounts, receipt: String)
    /// The job failed. `partial` is non-nil when the daemon committed some
    /// work before the failure — this must NOT be reported as complete success
    /// (requirement 8).
    case failed(reason: String, partial: TransferCounts?)
    /// The job was cancelled. `stage` carries the daemon's report of whether
    /// work was committed before cancellation (requirement 6).
    case cancelled(stage: CancellationStage)
}
