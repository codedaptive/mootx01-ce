//! ARIA v2 request-processing chain.
//!
//! This module implements [`V2CallChain`], the ARIA v2 pre/post processor:
//! three ordered hook sequences that wrap a single v2 tool call.
//!
//! * **Transform** — runs before argument decode.  A hook can remove a key
//!   the strict decoder rejects.  In production the chain registry's
//!   pre-decode registrations occupy positions 1 to 4 of this phase; each
//!   concern holds its own position so none collides.
//!
//! * **Ingress (record)** — runs after the frozen guard and after decode.
//!   Counting lives here because a refused call and a decode-failed call are
//!   not calls.
//!
//! * **Egress** — runs after the handler returns.
//!
//! The name "call_chain" is deliberate.  "Door" is already taken in this kit:
//! it is the recall-strategy selector on `moot_memory_search` (values: rrf /
//! matrixAware / raw / guess), backed by `DoorManifest` and
//! `provisionDoorConfig`, with its argument exercised in
//! `tests/aria_v2_memory_search_arg_tests.rs`.  A second unrelated "door"
//! module in the same kit would be read as recall-strategy code.

mod gate_hook;
mod ingress_hook;
mod pre_decode_hook;
mod transform_hook;
mod v2_call_chain;
mod v2_call_chain_debug;
mod v2_call_chain_error;
mod v2_call_chain_error_display;
mod v2_call_chain_error_error;
mod v2_call_chain_new;
mod v2_call_chain_run_egress;
mod v2_call_chain_run_ingress;
mod v2_call_chain_run_transform;
mod v2_chain_registration;
mod v2_chain_registration_impl;
mod v2_egress_decision;
mod v2_egress_hook;
mod v2_egress_outcome;
mod v2_halt_reason;
mod v2_hook_failure;
mod v2_hook_phase;
mod v2_ingress_outcome;
mod v2_transform_outcome;

pub use gate_hook::GateHook;
pub use ingress_hook::IngressHook;
pub use pre_decode_hook::PreDecodeHook;
pub use transform_hook::TransformHook;
pub use v2_call_chain::V2CallChain;
pub use v2_call_chain_error::V2CallChainError;
pub use v2_chain_registration::V2ChainRegistration;
pub use v2_egress_decision::V2EgressDecision;
pub use v2_egress_hook::V2EgressHook;
pub use v2_egress_outcome::V2EgressOutcome;
pub use v2_halt_reason::V2HaltReason;
pub use v2_hook_failure::V2HookFailure;
pub use v2_hook_phase::V2HookPhase;
pub use v2_ingress_outcome::V2IngressOutcome;
pub use v2_transform_outcome::V2TransformOutcome;
