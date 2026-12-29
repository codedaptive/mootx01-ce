import Foundation

/// CONTRACT-06: The stage at which a job was cancelled.
///
/// Requirement 6 (verbatim): "Cancellation reports whether the job stopped
/// before, during, or after committed work."
///
/// All three cases are structurally distinct — the model never collapses
/// them. `beforeCommit` is the only case that guarantees no estate mutation
/// or export file was written.
public enum CancellationStage: Sendable, Equatable {
    /// The job was cancelled before any estate mutation or export write occurred.
    /// Requirement 4: cancellation at this stage changes nothing.
    case beforeCommit
    /// The job was cancelled while a commit was in progress.
    /// `partial` is the daemon's count of what was committed before stop.
    case duringCommit(partial: TransferCounts)
    /// The job was cancelled after the daemon had already committed work.
    /// `counts` is the daemon's record of what was committed before the cancel.
    case afterCommit(counts: TransferCounts)
}
