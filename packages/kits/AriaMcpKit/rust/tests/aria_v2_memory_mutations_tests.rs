//! Tests for the v2 memory mutation operations: strict request decoding, the
//! typed service over a recording authority and lower, and the discipline
//! violation refusals, including through the selected door.
//!
//! The tests live in `aria_v2_memory_mutations_tests/`; `support.rs` holds the
//! shared ids, the argument builder and the recording `Authority` and `Lower`.

mod support;
mod update_requests;
mod service_outcomes;
mod discipline_violations;
