// The unit-group test executable for the crate: tests that open no store and touch no file.
// Every file listed here is a module of this program instead of its own statically linked
// executable, so a change relinks one program, not one per file. Run one file's tests with a
// name filter: `CARGO_TEST_ARGS="--test main <module>::"`. A new unit test file is added here
// as `mod <file>;`; autotests is off in the manifest, so a file that is not listed does not run.
// The SQLite-backed tests are the integration group, in tests/integration/main.rs.
//
// Process-wide state: neither module touches any.

mod conformance_unit;
mod lifecycle_unit;
