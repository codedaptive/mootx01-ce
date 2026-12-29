// action_outcome/action_outcome_cell.rs
//
// `ActionOutcomeCell`.

use substrate_types::hlc::HLC;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ActionOutcomeCell {
    pub success_count: u32,
    pub total_count: u32,
    pub last_update_hlc: HLC,
}
