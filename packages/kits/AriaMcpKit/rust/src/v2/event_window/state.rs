use super::{EventWindow, InvalidWindow};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum State {
    /// Neither argument was given on this call.
    Absent,
    Window(EventWindow),
    Invalid(InvalidWindow),
}
