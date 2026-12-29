// action_outcome/ord_for_action_outcome_key.rs
//
// `Ord` for `ActionOutcomeKey`.

use super::ActionOutcomeKey;

impl Ord for ActionOutcomeKey {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.packed().cmp(&other.packed())
    }
}
