// action_outcome/action_outcome_key.rs
//
// `ActionOutcomeKey`: Composite key (action_kind, outcome_category) into the matrix.

/// Composite key (action_kind, outcome_category) into the matrix.
/// Both fields fit in 6 bits per bitmap-tier invariant I-6.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ActionOutcomeKey {
    pub action_kind: u8,
    pub outcome_category: u8,
}
