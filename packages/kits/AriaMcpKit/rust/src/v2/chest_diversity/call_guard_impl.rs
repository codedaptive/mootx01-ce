use super::call::CALL;
use super::CallGuard;

impl CallGuard {
    pub(crate) fn new() -> Self { Self(CALL.with(|s| s.replace(None))) }
}
