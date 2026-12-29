//! `SubjectBackfillReport`: One subject-backfill sweep's outcome.

/// One subject-backfill sweep's outcome. Counts are per-call except
/// `remaining_debt`, the estate-wide presence debt AFTER the sweep.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubjectBackfillReport {
    /// Subjects written this sweep.
    pub written: usize,
    /// Drawers refused this sweep, by the producer or because its answer
    /// stayed inadmissible after the cut; each carries the producer's
    /// refusal marker and has left its lane.
    pub refused: usize,
    /// Producer outputs skipped unmarked as inadmissible. The sweep marks
    /// every inadmissible answer refused, so this reads 0; it is kept so a
    /// regression to skipping shows.
    pub skipped_inadmissible: usize,
    /// Estate-wide subject debt after the sweep.
    pub remaining_debt: usize,
}
