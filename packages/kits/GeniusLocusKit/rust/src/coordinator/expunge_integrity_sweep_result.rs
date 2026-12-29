//! `ExpungeIntegritySweepResult`: The outcome of a single-estate expunge integrity sweep.

/// The outcome of a single-estate expunge integrity sweep.
///
/// `remediated_count`: rows that were tombstoned without an audit event,
/// had their cross-kit delete re-attempted, and were sealed with a
/// "tombstone" (success) audit.
///
/// `orphaned_count`: rows that were tombstoned without an audit event,
/// had their cross-kit delete re-attempted, but the re-attempt also failed;
/// sealed with an "expungeOrphan" audit so the row is now auditable.
///
/// `per_row_errors`: one string per row that could not be remediated,
/// pairing the row_id with the failure reason. The sweep is partial-success:
/// rows that could be remediated are sealed; failures are collected here
/// and do not block other rows from being processed.
///
/// An `Err` return from `run_expunge_integrity_sweep` indicates a fatal
/// query failure (the orphan-query itself could not execute) rather than
/// a per-row remediation failure. Per-row failures are always returned in
/// `per_row_errors`, never as `Err`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ExpungeIntegritySweepResult {
    /// Rows successfully re-deleted and sealed with the success audit.
    pub remediated_count: usize,
    /// Rows where the re-delete also failed; sealed with expungeOrphan.
    pub orphaned_count: usize,
    /// Per-row error strings for rows that could not be remediated and
    /// could not be sealed as expungeOrphan either. Format: "row_id: reason".
    pub per_row_errors: Vec<String>,
}
