//! The one dispatch-local `CALL` state of the running call.
use std::cell::RefCell;

use super::state::State;

thread_local! { pub(super) static CALL: RefCell<State> = RefCell::new(State::default()); }
