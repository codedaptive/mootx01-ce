use crate::adjectives::State;
use crate::error::LocusKitError;
use substrate_lib::row_state::{transition, RowState, RowVerb};

/// Validate a proposed state transition.
///
/// - `from`: current state of the row.
/// - `to`: proposed new state. Must equal the state produced by applying
///   `via` to `from` per cookbook §9.2's transition map.
/// - `via`: the verb initiating the transition. Use `RowVerb` cases
///   directly (cookbook canonical verb namespace).
///
/// Returns `Err(LocusKitError::DisciplineViolation)` if the `(from, via)`
/// pair has no entry in cookbook §9.2 OR if the entry's target state
/// differs from the passed `to`.
pub fn validate(from: State, to: State, via: RowVerb) -> Result<(), LocusKitError> {
    // Convert LocusKit::State to substrate_lib::RowState. The raw values are
    // identical (cookbook §2.3).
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
    // Cookbook §9.2 transition lookup.
    let next_row_state = match transition(prior_row_state, via) {
        Some(s) => s,
        None => {
            return Err(LocusKitError::DisciplineViolation {
                from: from.raw_value(),
                to: to.raw_value(),
                reason: format!(
                    "no legal transition {:?} via {:?} in cookbook §9.2",
                    from, via
                ),
            });
        }
    };
    // Verb determines target; the caller's `to` must agree.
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
