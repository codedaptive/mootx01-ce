//! `AprioriRule`: One mined rule `antecedent → consequent` with five standard metrics and a raw
//! evidence count.

use crate::association_rule_mining::Item;

/// One mined rule `antecedent → consequent` with five standard metrics
/// and a raw evidence count.
///
/// `antecedent` is sorted ascending on `Item`'s natural `(field, value)`
/// order (which is equivalent to packed-key order) for deterministic
/// equality and serialisation across versions.
///
/// `conviction` is `f64::INFINITY` when `confidence >= 1.0`.
#[derive(Debug, Clone, PartialEq)]
pub struct AprioriRule {
    pub antecedent: Vec<Item>,
    pub consequent: Item,
    pub support: f64,
    pub confidence: f64,
    pub lift: f64,
    pub conviction: f64,
    pub leverage: f64,
    /// Raw row count: rows containing the full antecedent ∪ consequent.
    pub evidence_count: usize,
}
