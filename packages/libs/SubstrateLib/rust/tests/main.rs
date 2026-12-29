// One test executable for the crate. Every file in this directory is a module of this
// program instead of its own statically linked executable, so a change relinks one
// program, not one per file, and the shared Rust cache holds one copy of the kit stack.
// Run one file's tests with a name filter: `CARGO_TEST_ARGS="<module>::"`. A new test
// file is added here as `mod <file>;`; autotests is off in the manifest, so a file that
// is not listed does not run.

mod serial;

mod substrate_error_text;
mod substrate_lib_telemetry_tests;
mod support;
mod verbs_clock_refusal;
mod verbs_parity_vectors;
