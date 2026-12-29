use substrate_types::hlc::HLCError;
use substrate_types::row::RowId;
use crate::row_state::RowState;

mod substrate_error_display;
mod substrate_error_error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SubstrateError {
    InvalidStateTransition { from: RowState, to: RowState, verb: String },
    MissingLatticeAnchor,
    InvalidNounType,
    RowNotFound(RowId),
    ForbiddenStateCombination(String),
    AlreadyTombstoned(RowId),
    /// The audit clock has no successor stamp; the verb wrote nothing.
    CounterExhausted(HLCError),
}
