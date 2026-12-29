use crate::adjectives::State;
use crate::error::LocusKitError;
use substrate_lib::row_state::{
    validate as sl_validate, BitmapFields, RowState, RowStateError, RowVerb,
};

/// Validate the transition and the field-level invariants in one call.
/// Routes through SubstrateLib's `row_state::validate`, which composes
/// `transition()` with `check_forbidden_combinations`, enforcing cookbook
/// §9.5 (accepted ⇒ trust canonical, derived or proposed, raw 3-5) and
/// §9.5.2 (withdrawn/rejected raw-value invariants). S-5 imposes no invariant
/// on a tombstoned row's flag bits (cookbook §9.5): bitmaps persist through
/// tombstone, so `check_forbidden_combinations` applies only the
/// state-independent I-22 check (secret is never exportable) to a tombstoned
/// row.
///
/// No production path calls this overload. `DrawerStore::mutate_state` is
/// admitted through `substrate_lib::audit_gate::admit`, which calls the same
/// `row_state::validate`. Legality-only callers (e.g. unit tests) use
/// `validate` (`validate.rs`).
///
/// `fields`: POST-WRITE BitmapFields. The caller MUST pass the adjective
/// bitmap with the new state already encoded in bits 0-5; SubstrateLib's
/// S-2 check reads the state back from the bitmap and asserts it matches
/// the next state.
pub fn validate_with_fields(
    from: State,
    to: State,
    via: RowVerb,
    fields: BitmapFields,
) -> Result<(), LocusKitError> {
    let prior_row_state = match RowState::from_raw(from.raw_value() as u8) {
        Some(s) => s,
        None => {
            return Err(LocusKitError::DisciplineViolation {
                from: from.raw_value(),
                to: to.raw_value(),
                reason: format!(
                    "internal: cannot bridge State::{:?} (raw {}) to RowState",
                    from,
                    from.raw_value()
                ),
            });
        }
    };

    let next_row_state = match sl_validate(prior_row_state, via, fields) {
        Ok(next) => next,
        Err(RowStateError::IllegalTransition(s, v)) => {
            return Err(LocusKitError::DisciplineViolation {
                from: from.raw_value(),
                to: to.raw_value(),
                reason: format!("no legal transition {:?} via {:?} in cookbook §9.2", s, v),
            });
        }
        Err(RowStateError::ViolatesInvariant(msg)) => {
            return Err(LocusKitError::DisciplineViolation {
                from: from.raw_value(),
                to: to.raw_value(),
                reason: format!("invariant violation: {}", msg),
            });
        }
    };

    if (next_row_state as u8 as i64) != to.raw_value() {
        return Err(LocusKitError::DisciplineViolation {
            from: from.raw_value(),
            to: to.raw_value(),
            reason: format!(
                "verb {:?} from {:?} produces {:?} (raw {}), not {:?}",
                via, from, next_row_state, next_row_state as u8, to
            ),
        });
    }
    Ok(())
}
