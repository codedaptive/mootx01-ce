// The unit test executable for the crate. Every unit file in this directory is a module of this
// program instead of its own statically linked executable, so a change relinks one
// program, not one per file. Run one file's tests with a name filter:
// `CARGO_TEST_ARGS="<module>::"`. A new test file is added here as `mod <file>;`;
// autotests is off in the manifest, so a file that is not listed does not run.

mod fixture_parity;
mod fixture_parity_list;
// Shared with the integration program, which uses `rust_sources`.
#[allow(dead_code)]
mod fixture_parity_list_scan;
// Shared with the integration program, which uses `listed_names`.
#[allow(dead_code)]
mod fixture_parity_table;
mod installed_share_tests;
