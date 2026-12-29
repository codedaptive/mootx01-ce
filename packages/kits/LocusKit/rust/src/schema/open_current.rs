use super::{schema, KIT_ID, SCHEMA_VERSION};
use crate::error::LocusKitError;
use persistence_kit::Storage;

pub fn open_current(storage: &dyn Storage, frozen: bool) -> Result<bool, LocusKitError> {
    let stored = storage.current_schema_version_for(KIT_ID).map_err(LocusKitError::Storage)?;
    let fresh = stored == 0 && !frozen && storage.has_no_tables().map_err(LocusKitError::Storage)?;
    if stored < SCHEMA_VERSION && !fresh {
        return Err(LocusKitError::MigrationRequired {
            stored: i64::from(stored),
            required: i64::from(SCHEMA_VERSION),
        });
    }
    if frozen {
        storage.open_existing(&schema())
    } else {
        storage.open(&schema())
    }
    .map_err(LocusKitError::Storage)?;
    Ok(fresh)
}
