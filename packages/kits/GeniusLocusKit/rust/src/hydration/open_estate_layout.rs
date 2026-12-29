use super::{component_schemas, composite_schema, open_current_estate_layout};
use persistence_kit::{Storage, StorageResult};

/// Create the current layout on a store with no composite ledger row; on any other store validate
/// and register each component without DDL or a write.
pub fn open_estate_layout(storage: &dyn Storage) -> StorageResult<()> {
    let composite = composite_schema();
    if storage.current_schema_version_for(&composite.kit_id)? != 0 {
        return open_current_estate_layout(storage);
    }
    for component in component_schemas() {
        storage.open(&component)?;
    }
    storage.open(&composite)
}
