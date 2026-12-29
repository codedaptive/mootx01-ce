use super::{RowState, RowVerb, TransitionKey};
use super::transitions::transitions;

/// Computes the resulting state of a legal transition, or returns
/// None if the transition is illegal.
pub fn transition(from: RowState, verb: RowVerb) -> Option<RowState> {
    transitions().get(&TransitionKey::new(from, verb)).copied()
}
