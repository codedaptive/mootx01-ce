//! Tests for the v2 orchestration operations: strict request decoding, the
//! typed service over a recording provider, and the compact synthesis rows
//! served through the selected door.
//!
//! The tests live in `aria_v2_orchestration_tests/`; `support.rs` holds the
//! shared branch ids and the id and argument builders.

mod support;
mod request_decoding;
mod service;
mod synthesis_rows;
