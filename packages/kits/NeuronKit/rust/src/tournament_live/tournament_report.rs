// tournament_live/tournament_report.rs
//
// The `TournamentReport` struct.

use super::{BranchScore, DisqualifiedBranch};

/// The outcome of a tournament. `winner` is advisory (I-16): the tournament
/// never promotes. `None` when every branch was disqualified or the input
/// was empty.
#[derive(Debug, Clone, PartialEq)]
pub struct TournamentReport {
    pub winner: Option<BranchScore>,
    pub ranking: Vec<BranchScore>,
    pub disqualified: Vec<DisqualifiedBranch>,
    /// Caller-supplied evaluation instant (never a system clock).
    pub evaluated_at: i64,
}
