use crate::row_state::{check_forbidden_combinations, BitmapFields, RowState, RowStateError};
use super::SubstrateError;

/// Forbidden-combination check for a row about to be written in `state`
/// with the given bitmaps. Returns `None` when the write is legal.
///
/// Delegates to `row_state::check_forbidden_combinations`, the single
/// SubstrateLib rule set (I-22 + S-1 + S-2 + S-4), so the verb driver applies
/// the same rules as the LocusKit mutation path. The check reads only the
/// adjective bitmap; provenance is unused here, so 0 is faithful.
pub(super) fn is_legal_row_state(state: RowState, adjective: i64, operational: i64) -> Option<SubstrateError> {
    let fields = BitmapFields {
        adjective: adjective as u64,
        operational: operational as u64,
        provenance: 0,
    };
    match check_forbidden_combinations(state, fields) {
        Ok(()) => None,
        Err(RowStateError::ViolatesInvariant(msg)) => {
            Some(SubstrateError::ForbiddenStateCombination(msg.to_string()))
        }
        // `check_forbidden_combinations` returns only `ViolatesInvariant`.
        // Any other variant is surfaced through its Display text, not dropped.
        Err(other) => Some(SubstrateError::ForbiddenStateCombination(other.to_string())),
    }
}
