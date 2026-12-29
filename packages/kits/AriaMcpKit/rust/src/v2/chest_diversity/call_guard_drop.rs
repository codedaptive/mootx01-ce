use super::call::CALL;
use super::CallGuard;

impl Drop for CallGuard {
    fn drop(&mut self) { CALL.with(|s| s.replace(self.0.take())); }
}
