import Foundation

/// CONTRACT-06: Terminal or partial record counts from a transfer job.
///
/// Requirement 7: completion must show all five count fields — transferred,
/// skipped, conflicted, excluded, and failed. The view must surface every
/// field; omitting any is a false-success path.
///
/// Requirement 8: partial jobs (failed > 0 with transferred > 0) must NOT
/// be summarised as complete success. The model and view read all five fields.
public struct TransferCounts: Sendable, Equatable {
    /// Records successfully transferred (imported or exported).
    public let transferred: Int
    /// Records skipped (already present, not eligible for overwrite, etc.).
    public let skipped: Int
    /// Records that conflicted with existing state and were not transferred.
    public let conflicted: Int
    /// Records excluded by privacy or policy constraints during execution.
    public let excluded: Int
    /// Records that failed to transfer despite the job reaching completion.
    public let failed: Int

    public init(
        transferred: Int,
        skipped: Int,
        conflicted: Int,
        excluded: Int,
        failed: Int
    ) {
        self.transferred = transferred
        self.skipped = skipped
        self.conflicted = conflicted
        self.excluded = excluded
        self.failed = failed
    }
}
