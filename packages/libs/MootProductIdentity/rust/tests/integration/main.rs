// The integration test executable for tests that need real files on disk.
// Add each integration test file here as a module; autotests is off in the manifest.
// The fixture parity table and scanner live beside the unit tests and are
// shared with that program through `#[path]`.

mod fixture_parity_list;
#[path = "../fixture_parity_list_scan.rs"]
mod fixture_parity_list_scan;
// Shared with the unit program, which reads each entry's `value`.
#[allow(dead_code)]
#[path = "../fixture_parity_table.rs"]
mod fixture_parity_table;
mod installed_share_tests;
mod scratch_dir;
mod settings_tests;
mod write_nested_values_tests;
mod write_values_boolean_tests;
