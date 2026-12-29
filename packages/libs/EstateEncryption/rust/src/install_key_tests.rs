//! Install key custody gates (ruling R-12, rules K-1..K-10).
//!
//! Every test passes the backup as `InstallKeyBackup::Directory(<tempdir>)`:
//! no test touches the real `HOME` backup folder. Temp directories are unique
//! per test (tag + pid + counter) under `std::env::temp_dir()`.

mod support;

mod record_name;
mod error_text;
mod load_install_key;
mod load_install_key_refusals;
mod create_install_key;
mod write_backup_record_file;
mod create_over_encrypted_estate;
mod encrypted_estate_candidates;
mod encrypted_estate_scan;
mod encrypted_estate_manifest;
#[cfg(not(windows))]
mod platform_default;
mod platform_default_product;
#[cfg(not(windows))]
mod platform_default_in_folder;
mod loaded_install_key_debug;
#[cfg(feature = "harness-keyfile")]
mod harness;
mod read_no_follow;
mod remove_install_key;
mod remove_install_key_refusals;
mod remove_install_key_backup;
mod move_install_key_backup;
mod repair_install_key;
mod read_install_key;
mod read_install_key_refusals;
mod create_key_file_atomic;
mod create_key_file_stale_temp;
