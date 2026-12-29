// action_outcome/action_outcome_key_impl.rs
//
// Inherent impl of `ActionOutcomeKey`.

use super::ActionOutcomeKey;

impl ActionOutcomeKey {
    pub fn new(action_kind: u8, outcome_category: u8) -> Self {
        assert!(action_kind < 64, "action_kind must fit in 6 bits (bitmap o07)");
        assert!(outcome_category < 64, "outcome_category must fit in 6 bits (bitmap o08)");
        Self { action_kind, outcome_category }
    }

    pub fn packed(&self) -> u16 {
        ((self.action_kind as u16) << 8) | (self.outcome_category as u16)
    }
}
