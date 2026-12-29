// The validation-group test program for the crate (run with GROUP=validation): tests whose
// result is a measurement compared with a target, such as an elapsed-time threshold. Every
// file in this directory is a module of this program. Cargo.toml declares it with
// `test = false`, so the unit run leaves it out. Run one file's tests with a name filter:
// `CARGO_TEST_ARGS="--test validation <module>::"`. A new test file is added here as
// `mod <file>;`; autotests is off in the manifest, so a file that is not listed does not run.

mod daemon_client_inline_tests;
