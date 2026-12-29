//! `AssociationRule`: One mined pairwise rule `antecedent → consequent` with the five standard metrics.

use super::Item;

/// One mined pairwise rule `antecedent → consequent` with the five
/// standard metrics. `conviction` is `f64::INFINITY` when
/// confidence == 1 (the consequent always follows the antecedent).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AssociationRule {
    pub antecedent: Item,
    pub consequent: Item,
    pub support: f64,
    pub confidence: f64,
    pub lift: f64,
    pub conviction: f64,
    pub leverage: f64,
}
