//! Inherent impl of `MiningThresholds`.

use super::MiningThresholds;

impl MiningThresholds {
    pub fn new(min_support: f64, min_confidence: f64) -> Self {
        Self {
            min_support,
            min_confidence,
        }
    }
}
