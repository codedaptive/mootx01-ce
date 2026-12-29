// pool_reducer/write_table.rs — write_table, the table artifact serialised and atomically replaced.

use super::{write_atomic, PoolReducerError, TableArtifact};
use std::path::Path;

/// Serialises `artifact` and atomically replaces the file at `path`.
pub(super) fn write_table(path: &Path, artifact: &TableArtifact) -> Result<(), PoolReducerError> {
    // Pretty-printed JSON, with fields in struct declaration order. The artifact
    // shape must match the other port's, modulo whitespace.
    let json = serde_json::to_vec_pretty(artifact)
        .map_err(|e| PoolReducerError::TableWriteFailed(format!("serialise error: {}", e)))?;
    write_atomic(path, &json)
        .map_err(|e| PoolReducerError::TableWriteFailed(format!("{}: {}", path.display(), e)))
}
