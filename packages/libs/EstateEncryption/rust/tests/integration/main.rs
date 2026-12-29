// The seam integration-test program. The runner selects GROUP=integration because
// its source is under tests/integration/. It needs the test-seams feature; each
// file below is one module.

// The helpers this program shares with the lib's unit tests; src/lib.rs includes the
// same file.
#[path = "../test_support/mod.rs"]
mod test_support;

mod backup_folder_adopt_tests;
mod backup_folder_concurrent_create_tests;
mod owner_only_seams_tests;
mod create_key_file_seamed_tests;
mod install_key_tests;
mod encrypting_dir_guard_tests;
// Pins a unix mode on a real temp file: unix only.
#[cfg(unix)]
mod pin_owner_only_tests;
// Creates through the Windows owner-only form on a real missing folder: Windows only.
#[cfg(windows)]
mod create_new_owner_only_windows_tests;
