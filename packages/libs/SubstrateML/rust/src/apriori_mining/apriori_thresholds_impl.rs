//! Inherent impl of `AprioriThresholds`.

use super::AprioriThresholds;

impl AprioriThresholds {
    pub fn new(
        min_support: f64,
        min_confidence: f64,
        min_lift: f64,
        max_k: usize,
    ) -> Self {
        Self {
            min_support,
            min_confidence,
            min_lift,
            max_k: max_k.max(2),
        }
    }
}
