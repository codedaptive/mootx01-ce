use super::{component_schemas, composite_schema};
use persistence_kit::{Storage, StorageResult};

pub(crate) fn open_current_estate_layout(storage: &dyn Storage) -> StorageResult<()> {
    storage.open_existing(&composite_schema())?;
    for component in component_schemas() {
        storage.open_existing(&component)?;
    }
    Ok(())
}
