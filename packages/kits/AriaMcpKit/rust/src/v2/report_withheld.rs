//! Dispatch-local optional count, never session state. Rust dispatch is
//! synchronous; the guard restores the enclosing call on return or unwind.

mod call_guard;
mod call_guard_drop;
mod call_guard_impl;
mod call_state;
mod configure;
mod egress;
mod enabled;
mod recall;
mod record;
mod state;

pub(crate) use call_guard::CallGuard;
pub(crate) use configure::configure;
pub(crate) use egress::egress;
pub(crate) use enabled::enabled;
pub(crate) use recall::recall;
pub(crate) use record::record;
