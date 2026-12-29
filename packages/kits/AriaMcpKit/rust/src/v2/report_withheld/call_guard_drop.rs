//! Restores the enclosing call's state when the guard drops.
use super::call_guard::CallGuard;
use super::call_state::CALL;

impl Drop for CallGuard {
    fn drop(&mut self) { CALL.with(|s| s.replace(std::mem::take(&mut self.0))); }
}
