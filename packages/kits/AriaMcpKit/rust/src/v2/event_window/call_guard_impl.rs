use super::call::CALL;
use super::state::State;
use super::CallGuard;

impl CallGuard {
    pub(crate) fn new() -> Self { Self(CALL.with(|s| s.replace(State::Absent))) }
}
