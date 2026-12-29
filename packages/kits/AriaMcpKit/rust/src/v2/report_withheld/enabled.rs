//! Whether this call asked for the withheld count.
use super::call_state::CALL;

pub(crate) fn enabled() -> bool { CALL.with(|s| s.borrow().enabled) }
