// action_outcome/partial_ord_for_action_outcome_key.rs
//
// `PartialOrd` for `ActionOutcomeKey`.

use super::ActionOutcomeKey;

impl PartialOrd for ActionOutcomeKey {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
