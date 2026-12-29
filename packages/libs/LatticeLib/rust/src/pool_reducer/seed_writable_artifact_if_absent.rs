// pool_reducer/seed_writable_artifact_if_absent.rs — seed_writable_artifact_if_absent, the first-run copy of the bundled table.

use super::{write_atomic, PoolReducerError};
use crate::word_class_table::BUNDLED_TABLE_JSON;
use std::fs;
use std::path::Path;

/// Seeds an absent writable artifact at `path` from the bundled bytes.
/// Existing files are left for `reconcile_writable_artifact` to check; only
/// artifacts stamped with the bundled version retain their accumulated learning.
///
/// The bundled table is embedded at compile time in `BUNDLED_TABLE_JSON`. The
/// reducer cannot write back into the binary, so it needs a writable copy on
/// disk. This function creates that copy the first time the reducer runs,
/// eliminating the `TableReadFailed` error that would otherwise occur when no
/// prior reduce run has taken place.
///
/// Parent directories are created with `create_dir_all` so the full
/// `…/lattice/` path is created on the first run.
pub(super) fn seed_writable_artifact_if_absent(path: &Path) -> Result<(), PoolReducerError> {
    if path.exists() {
        return Ok(());
    }

    // Create parent directories (e.g., `…/lattice/`) if needed.
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| {
            PoolReducerError::TableWriteFailed(format!(
                "cannot create lattice dir {:?}: {}",
                parent, e
            ))
        })?;
    }

    write_atomic(path, BUNDLED_TABLE_JSON).map_err(|e| {
        PoolReducerError::TableWriteFailed(format!(
            "cannot seed writable artifact {:?}: {}",
            path, e
        ))
    })?;

    Ok(())
}
