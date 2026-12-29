// brain/end_of_day_tournament/tournament_report.rs — the outcome of one
// end-of-day tournament pass.

/// Outcome of one end-of-day tournament pass.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TournamentReport {
    /// Number of preference observations fed to the estimator (one per
    /// minute group with two or more distinct UUID targets).
    pub contests: usize,

    /// Number of `recall_ratings` rows written by this pass.
    pub rated_drawers: usize,
}
