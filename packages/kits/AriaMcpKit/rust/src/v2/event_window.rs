//! event_window.rs — the per-call `start_date` / `end_date` global modifiers.
//!
//! Stripped at the door by the chain registry before strict decoding and
//! kept per call in thread-local state (the dispatcher runs one call per
//! thread, the same shape as `chest_diversity`). The window is a FILTER,
//! never a weight: the row-returning operations (search, the recall verbs,
//! the list verb, fact search and fact timeline, and the row-returning
//! lenses) AND it into their frame as `EventAfter` / `EventBefore` before
//! the fetch, so a row whose event time falls outside the window is never a
//! candidate. Writes, status, help, dreaming, reindex and the synthesis
//! lenses ignore it.
//!
//! A malformed or inverted bound is NOT fail-open: a silently dropped date
//! filter would hand the AI rows it asked to exclude. The door cannot refuse
//! (a transform hook's error is contained by the chain), so the parse
//! outcome is parked here and the first row-returning seam that reads it
//! answers `invalid_argument`. An operation that never reads the window is
//! unaffected by a malformed value, which is the documented "applied to
//! row-returning verbs only" contract.

mod apply;
mod call;
mod call_guard;
mod call_guard_drop;
mod call_guard_impl;
mod configure;
mod event_window_impl;
mod event_window_keys;
mod event_window_type;
mod filters;
mod invalid_window;
mod parse;
mod parse_bound;
mod provider_window;
mod state;
mod window;
#[cfg(test)]
mod call_guard_tests;
#[cfg(test)]
mod event_window_impl_tests;
#[cfg(test)]
mod parse_bound_tests;
#[cfg(test)]
mod window_tests;

pub use event_window_keys::{END_KEY, START_KEY};
pub use event_window_type::EventWindow;
pub use invalid_window::InvalidWindow;
pub use parse_bound::parse_bound;
pub(crate) use apply::apply;
pub(crate) use call_guard::CallGuard;
pub(crate) use configure::configure;
pub(crate) use filters::filters;
pub(crate) use provider_window::provider_window;
pub(crate) use window::window;
