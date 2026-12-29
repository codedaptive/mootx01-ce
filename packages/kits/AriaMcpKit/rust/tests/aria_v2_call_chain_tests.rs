//! Tests for [`aria_mcp::v2::call_chain`].
//!
//! Hooks are sync `fn -> Result`. Ingress arguments are `JsonValue`; egress
//! results are `serde_json::Value`, the type the synchronous v2 handler returns.
//!
//! The tests live in `aria_v2_call_chain_tests/`: one file per behaviour, with the
//! argument builder, marker transform and hook error double in `support.rs`.

mod support;

mod egress_order;
mod gates;
mod hook_failures;
mod ingress;
mod pass_through;
mod registration;
