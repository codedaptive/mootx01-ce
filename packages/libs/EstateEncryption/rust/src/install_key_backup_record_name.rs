//! The test-only backup record name for a key directory.

use crate::{fnv1a64_hex, standardized_directory, MigrationResult};
use std::path::Path;

/// Name of the backup record for the key directory `directory`: lowercase hex
/// FNV-1a-64 of the standardized path (see `standardized_directory`).
///
/// Test-only: `load_install_key` and `create_install_key` need the standardized
/// path as well as the name, so they standardize once and hash that string
/// themselves rather than calling this (a second `current_dir` read could
/// disagree with the first). The tests use it to locate records.
#[cfg(test)]
pub(crate) fn install_key_backup_record_name(directory: &Path) -> MigrationResult<String> {
    Ok(fnv1a64_hex(standardized_directory(directory)?.as_bytes()))
}
