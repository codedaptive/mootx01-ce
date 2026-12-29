// precedence/antecedent_rank.rs
//
// The `AntecedentRank` struct.

use substrate_ml::temporal_causality_fold::TemporalFieldCoord;

/// One antecedent ranked by co-occurrence count.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AntecedentRank {
    /// Antecedent field-value coordinate that precedes the target.
    pub source: TemporalFieldCoord,
    /// Log-spaced lag bucket in minutes for this pair.
    pub lag_bucket: i32,
    /// Observation count from the T-matrix for this (source → target, lag) triple.
    pub count: i64,
}
