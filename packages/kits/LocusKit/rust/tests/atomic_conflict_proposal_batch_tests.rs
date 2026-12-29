//! Batch contradiction-proposal filing (LOCUSKIT_SPEC § 5): g1-g9 have Swift
//! twins; g10 checks Rust's refusal default. Storage gates run on SQLite and
//! InMemory; g6 compares values without a backend and g10 uses a custom store.
//! The error-rollback gate injects an observer finish fault before commit.
//!
//! The tests live in `atomic_conflict_proposal_batch_tests/`, one file per gate group;
//! the fixture, request builders and outcome helpers are in `support.rs`.

mod support;
mod stale_requests;
mod fresh_retry_and_duplicates;
mod outcome_shape;
mod observer_and_rollback;
mod telemetry;
mod fail_closed_default;
