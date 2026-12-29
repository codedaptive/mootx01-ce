use super::{RowState, RowVerb};

/// Errors from row-state transition validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RowStateError {
    /// The verb is not allowed from this state.
    IllegalTransition(RowState, RowVerb),
    /// The transition would break a safety invariant; carries the description.
    ViolatesInvariant(&'static str),
}
