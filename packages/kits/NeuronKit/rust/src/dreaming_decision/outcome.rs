// dreaming_decision/outcome.rs
//
// The `Outcome` struct.

use std::collections::BTreeMap;

use super::EmittedCandidate;

/// The cycle's decisions. `updated_consolidated` folds the EWC++ value for
/// every observation considered (not just the emitted ones).
#[derive(Clone, Debug, PartialEq)]
pub struct Outcome {
    pub emitted: Vec<EmittedCandidate>,
    pub suppressed_duplicates: usize,
    pub below_threshold: usize,
    pub scores: BTreeMap<String, f32>,
    pub updated_consolidated: BTreeMap<String, f32>,
}
