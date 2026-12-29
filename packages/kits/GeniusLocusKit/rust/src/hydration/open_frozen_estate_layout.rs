use super::{composite_schema, frozen_composite_schema, open_current_estate_layout};
use persistence_kit::{Storage, StorageResult};

pub(crate) fn open_frozen_estate_layout(storage: &dyn Storage) -> StorageResult<()> {
    let stored = storage.current_schema_version_for(&composite_schema().kit_id)?;
    match frozen_composite_schema(stored) {
        Some(historical) => storage.open_existing(&historical),
        None => open_current_estate_layout(storage),
    }
}
