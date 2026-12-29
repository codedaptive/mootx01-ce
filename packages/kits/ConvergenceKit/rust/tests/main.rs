// The unit group's one test program for the crate; the integration group's program is
// tests/integration/main.rs. Every file in this directory is a module of this
// program instead of its own statically linked executable, so a change relinks one
// program, not one per file, and the shared Rust cache holds one copy of the kit stack.
// Run one file's tests with a name filter: `CARGO_TEST_ARGS="<module>::"`. A new test
// file is added here as `mod <file>;`; autotests is off in the manifest, so a file that
// is not listed does not run.

mod conflict_policy_vector_tests;
mod federation_drop_tests;
mod federation_durable_outbox_tests;
mod federation_inbound_event_tests;
mod federation_lww_tests;
mod federation_observer_drain_tests;
mod federation_observer_outbox_tests;
mod federation_outbox_overflow_probe_tests;
mod federation_projection_tests;
mod federation_skew_tests;
mod federation_tests;
mod field_lww_engine_tests;
mod integrity_hook_tests;
mod json_conformance_tests;
mod none_engine_tests;
mod outbound_decision_tests;
mod wire_format_tests;
mod update_body_adoption_tests;
