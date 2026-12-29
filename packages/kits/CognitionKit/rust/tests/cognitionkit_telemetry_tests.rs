//! CognitionKit self-report telemetry integration tests.
//!
//! Mirrors the Swift suite in
//! Tests/CognitionKitTests/CognitionKitTelemetryTests.swift.
//! The child modules include:
//!
//!   Disabled gate: no metric emitted when monitoring is OFF.
//!   GroundedSynthesis emissions: start + complete pair per run call.
//!   MigrationBenchmark emissions: start + complete pair per run call.
//!   Conformance: selected output fields are compared with monitoring ON and OFF
//!      to verify monitoring does not alter computed results (C-Det). Full output
//!      identity is not asserted — only the fields tested in each Conformance case.
//!
//! ISOLATION STRATEGY
//! These tests manipulate the global Intellectus singleton (enabled flag +
//! installed sink). Rust integration tests run in parallel by default.
//!
//! Every test that changes the singleton holds `crate::serial::global_lock`
//! for its entire duration and restores disabled + NoOpSink before releasing
//! it. All integration modules share that lock through `tests/main.rs`;
//! poison-error recovery lets subsequent tests run after a panic. Other
//! modules neither change the singleton nor emit the recipe metrics these
//! tests count.

mod support;
mod disabled_gate;
mod grounded_synthesis_emissions;
mod migration_benchmark_emissions;
mod output_conformance;
mod bias_stamp;
mod grounded_synthesis_stamp;
mod migration_benchmark_stamp;
mod viz_graph_estate_tag;
