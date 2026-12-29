//! Tests for the v2 contradiction hunt and proposal operations: request and
//! status wire shapes, the analysis cache, candidate evidence, and hunts and
//! proposals through the coordinator.
//!
//! The tests live in `aria_v2_contradictions_tests/`; they share `binding` and
//! `finding` from `contradictions_support.rs`.

#[path = "contradictions_support.rs"]
mod contradictions_support;
mod wire;
mod analysis_cache;
mod candidate_evidence;
mod coordinator;
