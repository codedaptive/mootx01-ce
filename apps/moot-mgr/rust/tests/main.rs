// The unit-group test program (rule 11): tests that open no store, socket, host or process.
// Each file here is a module of this one program. Add each unit test file here; autotests is
// off, so unlisted files do not run. Filter a module with
// CARGO_TEST_ARGS="--test main <module>::".
//
// The integration group is its own program, tests/integration/main.rs, run with
// GROUP=integration, and the validation group is tests/validation/main.rs, run with
// GROUP=validation. Four file names appear in both groups: tests/<file>.rs holds that file's
// unit tests and tests/integration/<file>.rs the rest.

mod estate_admin_merge_tests;
mod estate_admin_tests;
mod fatal_line_tests;
mod manager_prefs_tests;
mod manager_tests;
mod new_estate_posture_tests;
mod sse_stream_tests;
mod static_assets_tests;
mod topology_default_view_tests;
mod topology_estates_payload_tests;
mod topology_level_tests;
mod topology_snapshot_counts_tests;
