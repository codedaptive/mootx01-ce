use std::cell::RefCell;

use super::state::State;

thread_local! { pub(super) static CALL: RefCell<State> = const { RefCell::new(State::Absent) }; }
