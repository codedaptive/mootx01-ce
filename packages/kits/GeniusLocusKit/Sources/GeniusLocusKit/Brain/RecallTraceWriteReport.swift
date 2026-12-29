import Foundation

/// What one pass of the recall-trace writer did (`writeQueuedRecallTraces`,
/// and the readers' drain).
public struct RecallTraceWriteReport: Equatable, Sendable {
    /// Jobs whose rows are now in `recall_trace` and that left the queue:
    /// written by this pass, or found already written by id.
    public let jobsWritten: Int
    /// The rows of those jobs.
    public let rowsWritten: Int
    /// Jobs that could not be written and stay queued for a later pass.
    public let jobsHeld: Int
    /// Write transactions opened: one per batch of at most eight jobs, plus
    /// one per job when a batch is retried job by job.
    public let transactions: Int
    /// The pass stopped because a foreground call held the `ForegroundGate`.
    public let gaveWay: Bool
    /// The pass ran before the back-off's next attempt and claimed nothing.
    public let deferred: Bool

    init(jobsWritten: Int = 0, rowsWritten: Int = 0, jobsHeld: Int = 0, transactions: Int = 0,
         gaveWay: Bool = false, deferred: Bool = false) {
        self.jobsWritten = jobsWritten
        self.rowsWritten = rowsWritten
        self.jobsHeld = jobsHeld
        self.transactions = transactions
        self.gaveWay = gaveWay
        self.deferred = deferred
    }

    /// This report's counts plus `other`'s; either one's flags.
    func adding(_ other: RecallTraceWriteReport) -> RecallTraceWriteReport {
        RecallTraceWriteReport(
            jobsWritten: jobsWritten + other.jobsWritten, rowsWritten: rowsWritten + other.rowsWritten,
            jobsHeld: jobsHeld + other.jobsHeld, transactions: transactions + other.transactions,
            gaveWay: gaveWay || other.gaveWay, deferred: deferred || other.deferred)
    }
}
