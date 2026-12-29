// pool_reducer/reconcile_writable_artifact.rs — reconcile_writable_artifact, the version check and reseed of the writable table.

use super::load_table::load_table;
use super::move_file::move_file;
use super::{write_atomic, PoolReducerError};
use crate::word_class_table::{bundled_table_version, BUNDLED_TABLE_JSON};
use std::fs;
use std::path::Path;

/// Quarantines an artifact whose version differs from the bundled table's,
/// then writes fresh bundled bytes without carrying over its learned tokens.
/// Missing, undecodable, and same-version artifacts are left untouched.
/// Returns `TableWriteFailed` if quarantine creation, the move, or reseeding fails.
pub(crate) fn reconcile_writable_artifact(
    artifact: &Path,
    quarantine_dir: &Path,
) -> Result<(), PoolReducerError> {
    let existing = match load_table(artifact) {
        Ok(table) => table,
        Err(_) => return Ok(()),
    };
    if existing.table_version == bundled_table_version() {
        return Ok(());
    }

    fs::create_dir_all(quarantine_dir).map_err(|e| {
        PoolReducerError::TableWriteFailed(format!(
            "cannot create quarantine dir {:?}: {}", quarantine_dir, e
        ))
    })?;
    move_file(artifact, quarantine_dir);
    // move_file is best-effort for pool submissions. Reconciliation must not
    // overwrite an artifact that could not be moved safely into quarantine.
    if artifact.exists() {
        return Err(PoolReducerError::TableWriteFailed(format!(
            "cannot quarantine writable artifact {:?}", artifact
        )));
    }
    write_atomic(artifact, BUNDLED_TABLE_JSON).map_err(|e| {
        PoolReducerError::TableWriteFailed(format!(
            "cannot reseed writable artifact {:?}: {}", artifact, e
        ))
    })
}
