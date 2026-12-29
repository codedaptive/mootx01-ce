//! One integration-test program for the crate. With automatic discovery off,
//! every integration-test file must be declared here to run. Filter a module
//! with `CARGO_TEST_ARGS="--test main <module>::"`.
//!
//! `cognition_conformance` reads the shared `cognition_vectors.json` fixture
//! and checks that migration ranking reproduces the Swift-recorded values.
//! `distilled_savings_conformance` reads `distilled_savings_vectors.json` in
//! both ports and checks every expected field of `measure_distilled_savings`.
//! Both fixtures live under `Tests/CognitionKitTests/Fixtures`.
//! `cognitionkit_telemetry_tests` covers the self-report telemetry contract,
//! mirroring `CognitionKitTelemetryTests.swift` §1–§4. Its process-wide sink
//! and enabled flag are protected by the shared `serial` module.
//! `support` holds helpers shared with the `integration` target.

mod serial;
mod support;

mod cognition_conformance;
mod cognitionkit_telemetry_tests;
mod composed_recall;
mod connected_recall_empty_wing;
mod connected_recall_room;
mod declared_read_refusal;
mod distilled_savings_conformance;
mod distilled_savings_text;
mod scoped_recall_room;
mod signal_only_shaped_recall_tests;
mod signal_shaped_recall_room;
mod temporal_recall_room;
