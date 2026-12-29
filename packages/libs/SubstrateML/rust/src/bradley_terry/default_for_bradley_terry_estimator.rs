// bradley_terry/default_for_bradley_terry_estimator.rs
//
// `Default` for `BradleyTerryEstimator`.

use std::collections::HashMap;

use super::BradleyTerryEstimator;

impl Default for BradleyTerryEstimator {
    fn default() -> Self {
        Self {
            theta: HashMap::new(),
            learning_rate: 0.05,
            l2: 0.001,
        }
    }
}
