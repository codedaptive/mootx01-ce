//! Selected-signal wire, native RI, and authorization acceptance.
//!
//! Uses the real in-memory product adapters and RI training/publication path.
//! This tiny synthetic corpus is a wiring proof, not model-quality evidence.
//!
//! The tests live in `signal_only_aria_tests/`; `support.rs` holds the fixed
//! clock, the request decoder, the P01 fixture seed, the tool call and the
//! read-receipt check.

mod support;
mod argument_admission;
mod dispatcher_evidence;
mod server_authorization;
mod signal_discovery;
