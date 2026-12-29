use super::call::CALL;
use super::state::State;
use super::{EventWindow, InvalidWindow};

/// The window for the current call: `Ok(None)` when none was given;
/// `Err` when a bound was malformed or inverted.
pub(crate) fn window() -> Result<Option<EventWindow>, InvalidWindow> {
    CALL.with(|s| match &*s.borrow() {
        State::Absent => Ok(None),
        State::Window(w) => Ok(Some(*w)),
        State::Invalid(e) => Err(e.clone()),
    })
}
