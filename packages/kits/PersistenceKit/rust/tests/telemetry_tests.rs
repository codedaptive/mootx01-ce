// telemetry_tests.rs
//
// Integration tests for PersistenceKit's self-report telemetry surface.
//
// Test sections:
//   §1 Disabled gate: with monitoring OFF, report_storage_stats emits nothing.
//   §2 Enabled gate: with monitoring ON, the correct persistence.db.* metrics arrive.
//   §3 Metric shapes: names, tags, and values conform to the namespace spec.
//   §4 Conformance: StorageStats fields are structurally identical with monitoring ON or OFF.
//
// CRITICAL — Global singleton isolation:
//   Intellectus is a process-wide singleton (enabled flag + installed sink).
//   Cargo test can run tests in the same binary in parallel by default.
//   Tests that toggle the enabled flag or install a capturing sink must hold
//   crate::serial::global_lock() for their entire duration. All modules in
//   tests/main.rs share this one lock; poison recovery lets later tests run
//   after a panic without changing their explicit singleton setup/cleanup.

mod support;
mod gates;
mod shapes;
