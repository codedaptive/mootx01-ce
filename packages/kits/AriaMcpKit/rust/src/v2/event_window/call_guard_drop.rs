use super::call::CALL;
use super::state::State;
use super::CallGuard;

impl Drop for CallGuard {
    fn drop(&mut self) {
        let previous = std::mem::replace(&mut self.0, State::Absent);
        CALL.with(|s| s.replace(previous));
    }
}
