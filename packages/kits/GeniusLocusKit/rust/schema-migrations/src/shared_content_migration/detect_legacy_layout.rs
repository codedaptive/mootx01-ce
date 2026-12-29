// Structural detection of the legacy copy-lane layout.

use persistence_kit::Storage;
use std::sync::Arc;

use super::{SharedContentMigrationError, SharedContentMigrationState};

pub(crate) fn detect_legacy_layout(
    storage: &Arc<dyn Storage>,
) -> Result<Option<String>, SharedContentMigrationError> {
    let row_store = storage.row_store();
    let legacy_version = storage
        .current_schema_version_for("CorpusKit")
        .map_err(|error| SharedContentMigrationError::StorageFailure {
            state: SharedContentMigrationState::Discovered,
            reason: format!("legacy schema version: {error}"),
        })?;
    if let Err(error) = row_store.count("chunks", None) {
        if legacy_version == 0 {
            return Ok(None);
        }
        return Err(SharedContentMigrationError::StorageFailure {
            state: SharedContentMigrationState::Discovered,
            reason: format!("registered legacy chunks table is unreadable: {error}"),
        });
    }
    match row_store.count("corpus_metadata", None) {
        Ok(_) => Ok(Some("legacy-chunks+metadata".to_string())),
        Err(_) if legacy_version < 3 => Ok(Some("legacy-chunks".to_string())),
        Err(error) => Err(SharedContentMigrationError::StorageFailure {
            state: SharedContentMigrationState::Discovered,
            reason: format!("registered legacy metadata table is unreadable: {error}"),
        }),
    }
}
