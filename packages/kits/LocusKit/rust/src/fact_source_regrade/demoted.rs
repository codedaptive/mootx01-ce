use super::*;

/// `adjective` with its state field moved to contested (raw 2), every other
/// bit kept: the demotion of an accepted fact. It passes the table check
/// `audit_gate::admit` runs (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Scope,
/// Accepted facts): `row_state::validate` from Accepted
/// on `Contest`, the cookbook §9.3 edge, over the demoted bitmaps, and the
/// written state must be the table's next state. Returns the automaton's error
/// when the table refuses the edge or the demoted row is a forbidden
/// combination (I-22).
pub fn demoted(adjective: i64, operational: i64, provenance: i64) -> Result<i64, RowStateError> {
    let contested = (adjective & !STATE_FIELD) | RowState::Contested as i64;
    let next = validate(RowState::Accepted, RowVerb::Contest, BitmapFields {
        adjective: contested as u64,
        operational: operational as u64,
        provenance: provenance as u64,
    })?;
    if next != RowState::Contested {
        return Err(RowStateError::IllegalTransition(RowState::Accepted, RowVerb::Contest));
    }
    Ok(contested)
}
