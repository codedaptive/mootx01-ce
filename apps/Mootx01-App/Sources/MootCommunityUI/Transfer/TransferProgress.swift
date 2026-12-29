import Foundation

/// CONTRACT-06: Progress reported by the daemon for a running job.
///
/// Requirement 5: running jobs show truthful progress. The model renders
/// daemon-supplied counts verbatim — it never synthesizes progress estimates.
public struct TransferProgress: Sendable, Equatable {
    /// Records processed so far in the current job.
    public let processed: Int
    /// Total records in scope for this job (daemon-supplied).
    public let total: Int

    public init(processed: Int, total: Int) {
        self.processed = processed
        self.total = total
    }
}
