// pool_reducer/load_table.rs — load_table, the decoded table artifact at a path.

use super::{PoolReducerError, TableArtifact};
use std::fs;
use std::path::Path;

/// Loads and decodes the `WordClassTable.json` artifact from `path`.
pub(super) fn load_table(path: &Path) -> Result<TableArtifact, PoolReducerError> {
    let data = fs::read(path).map_err(|e| {
        PoolReducerError::TableReadFailed(format!("{}: {}", path.display(), e))
    })?;
    serde_json::from_slice(&data)
        .map_err(|e| PoolReducerError::TableReadFailed(format!("JSON decode error: {}", e)))
}
