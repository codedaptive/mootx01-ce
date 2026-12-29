//! `AprioriThresholds`.

// MARK: - Public types

/// Minimum-metric gates for the Apriori engine.
///
/// `max_k` bounds the total itemset size (antecedent + consequent).
/// At `max_k = 2` (one antecedent item) the output is equivalent to
/// `mine_association_rules` on the same data. Minimum effective value
/// is 2; values below 2 are promoted.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AprioriThresholds {
    pub min_support: f64,
    pub min_confidence: f64,
    pub min_lift: f64,
    /// Maximum total itemset size (antecedent items + 1 consequent).
    pub max_k: usize,
}
