//! Production chain registrations for the ARIA v2 call chain.
//!
//! This module holds the position constants and the factories that build the
//! [`crate::v2::call_chain::V2CallChain`] registrations. The pre-decode
//! (transform) factory runs once, in [`crate::dispatcher::Dispatcher::new`],
//! which stores its registrations on the dispatcher. The production (ingress
//! and egress) factory and the global mode declaration run once per call, at
//! the v2 dispatch choke point in [`crate::dispatcher::Dispatcher::tools_call`].
//!
//! ## Position constants
//!
//! Transform, ingress, and egress positions are independent ordinals: a
//! transform position of 10, an ingress position of 10, and an egress position
//! of 10 are all unrelated.  Position 1 on the egress chain is the exit-gate
//! slot, reserved for HammerGuard.  The tests module proves the slot semantics.
//!
//! ## Record phase placement invariant
//!
//! The ingress (record) chain runs after the frozen-mutation guard and after
//! argument decode.  Counting runs here because a refused call is not a call
//! and a decode-failed call is not a call.  The transform phase runs before
//! decode so a hook can remove or add a key before the strict decoder sees it.
//!
//! ## Arc requirement
//!
//! [`IngressHook`](crate::v2::call_chain::IngressHook) and the transform
//! variant of [`V2EgressHook`](crate::v2::call_chain::V2EgressHook) are
//! `Box<dyn Fn(...) + Send + Sync>` (implicitly `'static`).  A closure
//! capturing `&mode_session_state` (non-Clone, non-`'static`) fails to
//! compile.  The solution is
//! [`Arc<ModeSessionState>`](crate::mode_session_state::ModeSessionState) — the
//! struct uses `Mutex` for interior mutability, so `Arc<T>` suffices.  Clone
//! one `Arc` per call in the factory functions.

mod aria_v2_global_mode_declaration;
mod aria_v2_pre_decode_registrations;
mod aria_v2_production_registrations;
mod operation_owns_mode;
mod position_constants;
#[cfg(test)]
mod aria_v2_production_registrations_tests;

pub(crate) use aria_v2_global_mode_declaration::aria_v2_global_mode_declaration;
pub(crate) use aria_v2_pre_decode_registrations::aria_v2_pre_decode_registrations;
pub(crate) use aria_v2_production_registrations::aria_v2_production_registrations;
pub use position_constants::{
    EGRESS_COACHING, EGRESS_GATE_RESERVED, EGRESS_MODE, INGRESS_COACHING, INGRESS_MODE, TRANSFORM_RESERVED,
};
