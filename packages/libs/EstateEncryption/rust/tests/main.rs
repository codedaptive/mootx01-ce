// The crate's unit-group test program: the runner files it in the unit group, and the
// programs under tests/integration/ in the integration group. Every module below is part of
// this one executable, so a change relinks one program, not one per file. Run one file's
// tests with a name filter: `CARGO_TEST_ARGS="--test main <module>::"`. autotests is off in
// the manifest, so a file that is not listed here does not run. A new test file is added as
// `mod <file>;`.
//
// No shared lock module is needed: none of the six modules below changes a process-wide
// test switch, environment variable or working directory. Production code does write one
// piece of process-wide state: the first routed SQLite open records its initialization
// result in `SQLITE_INITIALIZE_RESULT` (src/sqlite_initialize_result.rs), which is set once and never cleared.
// Routed opens share that result; the feature-gated init seam is thread-local.
// Fixture regeneration writes the shared fixtures and must run alone, as documented in
// encrypted_format_fixtures.rs; the normal gate reads those fixtures into scratch copies.
// Each test module keeps its scratch directories under its own prefix
// (estate-convert-cli-, estate-encrypted-scan-, estate-format-gate-,
// estate-sqlcipher-engine-, estate-init-seam-). Four add a module-private AtomicUsize
// COUNTER; convert_cli names its directories by process id and test. A test that adds
// process-wide state, or opens a database file another module opens in place, must add a
// shared lock here, because the files share one process. SQLite's
// POSIX advisory locks are per process and per inode, so two modules opening the same path
// share lock state.
//
// Helpers that more than one module uses live in `common`, declared once below.

mod common;
mod convert_cli;
mod display_helpers_public;
mod encrypted_estate_scan;
mod encrypted_format_fixtures;
mod pre_encryption_aside_public;
mod sqlcipher_engine_version_tests;
#[cfg(feature = "test-init-seam")]
mod init_seam_feature;
