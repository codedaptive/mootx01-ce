//! `CallGuard::new`: start a fresh call state and keep the enclosing one.
use super::call_guard::CallGuard;
use super::call_state::CALL;
use super::state::State;

impl CallGuard {
    pub(crate) fn new() -> Self { Self(CALL.with(|s| s.replace(State::default()))) }
}
