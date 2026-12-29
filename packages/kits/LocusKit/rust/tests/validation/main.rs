// The validation-group test program for the crate (run with GROUP=validation):
// tests whose result is a measurement, such as the debt-read bench. Every file
// in this directory is a module of this program instead of its own executable.
// Run one file's tests with a name filter:
// `CARGO_TEST_ARGS="--test validation <module>::"`. A new test file is added
// here as `mod <file>;`; autotests is off in the manifest, so a file that is not
// listed does not run.
//
// `scratch` (tests/scratch.rs) and `debt_index_fixture`
// (tests/integration/debt_index_fixture.rs) are shared with the other programs
// and included through `#[path]`.

#[path = "../scratch.rs"]
mod scratch;
#[path = "../integration/debt_index_fixture.rs"]
mod debt_index_fixture;

mod debt_index_tests;
