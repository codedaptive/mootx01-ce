//! Test setup for dataset_associations: the zero mining thresholds every test mines with.

use substrate_ml::association_rule_mining::MiningThresholds;

pub(super) fn zero_thresholds() -> MiningThresholds {
    MiningThresholds::new(0.0, 0.0)
}
