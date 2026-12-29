// `ConflictSweepCounts`: the sweep report's outcome tallies.

/// Outcome tallies for the report's additive lines (M0 §7).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConflictSweepCounts {
    pub agreement: usize,
    pub compatible_plurality: usize,
    pub historical_succession: usize,
    pub proven_contradiction: usize,
    pub candidate_review: usize,
    /// InvalidInput + Irrelevant — pairs the typed lane could not judge
    /// (report line `unknown_or_invalid` together with unparsed facts).
    pub unknown_or_invalid: usize,
}
