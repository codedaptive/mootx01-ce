use crate::row_state;

mod gate_violation_display;

#[derive(Debug)]
pub enum GateViolation {
    UndeclaredField(String),
    IllegalValue(String, i64),
    BasisViolation(row_state::RowStateError),
    /// State encoded in the write does not match what `verb` produces, or a
    /// capture used a non-capture verb or an illegal initial state.
    StateInconsistentWithVerb(String),
    /// The event name a caller asked to record (verb token, event name) is
    /// neither the verb's own token nor registered for it in
    /// [`super::recorded_event_names`].
    UnregisteredEventName(String, String),
}
