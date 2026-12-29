// Clears the legacy removed-source rows through their owner.

use corpus_kit::removed_source_store::RemovedSourceStore;
use persistence_kit::Storage;
use std::sync::Arc;

use super::storage_failure::storage_failure;
use super::SharedContentMigrationState;
use super::SharedContentMigrationError;

/// Clear legacy rows through their owner while retaining its standalone table.
/// An absent table needs neither an owner attachment nor a new ledger entry.
pub(super) fn clear_legacy_removed_sources(
    storage: &Arc<dyn Storage>,
    state: SharedContentMigrationState,
) -> Result<(), SharedContentMigrationError> {
    if !storage
        .table_exists("removed_sources")
        .map_err(|error| storage_failure(state, error))?
    {
        return Ok(());
    }
    storage
        .open_existing(&RemovedSourceStore::schema_declaration())
        .map_err(|error| storage_failure(state, error))?;
    RemovedSourceStore::new(Arc::clone(storage))
        .delete_all()
        .map_err(|error| storage_failure(state, error))
}
