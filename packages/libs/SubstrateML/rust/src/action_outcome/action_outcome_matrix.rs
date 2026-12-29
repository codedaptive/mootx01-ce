// action_outcome/action_outcome_matrix.rs
//
// `ActionOutcomeMatrix`.

use std::collections::HashMap;

use super::{ActionOutcomeCell, ActionOutcomeKey};

#[derive(Debug, Clone, Default)]
pub struct ActionOutcomeMatrix {
    pub cells: HashMap<ActionOutcomeKey, ActionOutcomeCell>,
}
