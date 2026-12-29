//! chest_diversity.rs — the per-call `chest_diversity` global modifier
//! (ARIA_MCP_INTERFACE.md § 3.2, Global modifiers).
//!
//! Stripped at the door by the chain registry before strict decoding and
//! kept per call in thread-local state (the dispatcher runs one call per
//! thread, the same shape as `report_withheld`). `Some(true)` / `Some(false)`
//! is "on" / "off" given on the call; `None` is "not given", and the recall
//! operations then let the estate preference `chest_recall_diversity`
//! decide. Any other value is ignored, fail-open.

mod call;
mod call_guard;
mod call_guard_drop;
mod call_guard_impl;
mod configure;
mod value;
#[cfg(test)]
mod call_guard_tests;
#[cfg(test)]
mod configure_tests;

pub(crate) use call_guard::CallGuard;
pub(crate) use configure::configure;
pub(crate) use value::value;
