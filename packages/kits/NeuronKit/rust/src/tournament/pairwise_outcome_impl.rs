// tournament/pairwise_outcome_impl.rs
//
// Inherent impl of `PairwiseOutcome`.

use super::PairwiseOutcome;

impl PairwiseOutcome {
    /// A record with an explicit count.
    pub fn new(winner: &str, loser: &str, count: i64) -> Self {
        Self {
            winner: winner.to_string(),
            loser: loser.to_string(),
            count,
        }
    }

    /// A single comparison (`count == 1`).
    pub fn single(winner: &str, loser: &str) -> Self {
        Self::new(winner, loser, 1)
    }
}
