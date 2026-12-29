// One unit-test executable for the crate. Every file in this directory is a module of this
// program instead of its own statically linked executable, so a change relinks one
// program, not one per file, and the shared Rust cache holds one copy of the kit stack.
// Run one file's tests with a name filter: `CARGO_TEST_ARGS="<module>::"`. A new test
// file is added here as `mod <file>;`; autotests is off in the manifest, so a file that
// is not listed does not run. (The repo's Rust test shape: one test program
// per group per crate, as in GeniusLocusKit and CorpusKit; the integration group is
// `tests/integration/main.rs`.)

mod await_drain;
mod await_drain_snapshot;
mod bounded_claim;
mod boxed_forwarding;
mod checkpoint_probe;
mod checkpoints;
mod conformance;
mod dashed_job_id;
mod filesystem_support;
mod identifier_length_limit;
mod identifier_validation;
mod in_flight_count;
#[cfg(feature = "persistencekit")]
mod kit_job_support;
mod newest_submitted_at;
mod no_replace_publish;
#[cfg(feature = "persistencekit")]
mod parity;
mod payload_decode_refusal;
mod purge_completed;
mod reclaim_in_flight;
mod release_jobs;
mod stream_scoped;
#[cfg(feature = "persistencekit")]
mod undeclared_storage_refusal;
mod watch_drain_errors;
#[cfg(feature = "watch")]
mod watch_evented;
mod watch_polling;
