use super::{RowState, RowVerb};

mod transition_key_impl;

/// Composite key (from, verb) for the § 9 lifecycle table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TransitionKey {
    pub from: RowState,
    pub verb: RowVerb,
}
