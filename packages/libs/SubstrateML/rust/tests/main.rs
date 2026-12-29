//! One integration-test program for the crate: each test file is a module here,
//! so changes relink one executable rather than fourteen. With autotests disabled,
//! every integration-test file must be listed below to run. Filter one module with
//! `CARGO_TEST_ARGS="--test main <module>::"`.
//!
//! The modules share a process and Intellectus state. Tests that install a sink,
//! change its enabled flag, or can emit telemetry hold `serial::global_lock` for
//! the whole test, keeping exact sample assertions isolated from other modules.

mod serial;

mod anomaly_even_length_median;
mod cohesion_roster_tests;
mod conflict_projection_golden;
mod conflict_projection_overflow;
mod content_fingerprint_tests;
mod delta_feature_shared_vectors;
mod delta_numerical_swift_parity;
mod distillation_conformance;
mod feature_extractor_narrowing;
mod float_simhash_batch;
mod float_simhash_kernel_equivalence;
mod ppmi_conformance;
mod token_compaction_conformance;
mod viz_graph_signals_tests;
