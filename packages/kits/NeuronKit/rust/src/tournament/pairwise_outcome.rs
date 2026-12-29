// tournament/pairwise_outcome.rs
//
// The `PairwiseOutcome` struct.

use serde::{Deserialize, Serialize};

/// One directed win/loss record: `winner` beat `loser`, `count` times.
///
/// Invariant `winner != loser` is
/// enforced by the fitter (returns `SelfPairing`), not the
/// constructor, so a malformed record can still round-trip serde.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairwiseOutcome {
    pub winner: String,
    pub loser: String,
    /// Times this exact outcome occurred. Non-positive contributes no
    /// tally weight to the fit, but winner and loser are still added
    /// to the competitor set — can influence the connectivity gate.
    pub count: i64,
}
