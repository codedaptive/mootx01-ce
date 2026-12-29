use persistence_kit::Storage;

use crate::error::LocusKitError;

/// Whether `storage` holds LocusKit's schema, and so the manifest table.
pub fn exists(storage: &dyn Storage) -> Result<bool, LocusKitError> {
    Ok(storage
        .current_schema_version_for(crate::schema::KIT_ID)
        .map_err(LocusKitError::Storage)?
        > 0)
}
