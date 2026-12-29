use super::call::CALL;

/// The override for the current call, `None` when none was given.
pub(crate) fn value() -> Option<bool> { CALL.with(|s| *s.borrow()) }
