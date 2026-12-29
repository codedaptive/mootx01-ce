use super::{check_forbidden_combinations, transition, BitmapFields, RowState, RowStateError, RowVerb};

/// Validate that `(state, verb) → next` is legal and that the
/// resulting field combinations satisfy I-22. Returns Err on any
/// violation. This is the § 9 RowVerb transition gate used by AuditGate
/// and LocusKit's estate verbs; Substrate.mutate/withdraw use § 10.
pub fn validate(
    state: RowState,
    verb: RowVerb,
    fields: BitmapFields,
) -> Result<RowState, RowStateError> {
    let next = transition(state, verb)
        .ok_or(RowStateError::IllegalTransition(state, verb))?;
    check_forbidden_combinations(next, fields)?;
    Ok(next)
}
