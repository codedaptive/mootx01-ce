//! The per-call modifier state, shared by the guard, `configure` and `value`.
use std::cell::RefCell;

thread_local! { pub(super) static CALL: RefCell<Option<bool>> = const { RefCell::new(None) }; }
