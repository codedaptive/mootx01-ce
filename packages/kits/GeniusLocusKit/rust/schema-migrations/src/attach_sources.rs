use persistence_kit::Storage;

use crate::MigrationChainError;

pub(crate) fn attach_sources(storage: &dyn Storage) -> Result<(), MigrationChainError> {
    genius_locus_kit::hydration::attach_recorded_source_store_schemas(storage)
        .map_err(|e| MigrationChainError::Storage(format!("source-store declarations: {e}")))
}
