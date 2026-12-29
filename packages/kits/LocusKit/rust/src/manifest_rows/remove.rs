use persistence_kit::{Column, IsolationLevel, Storage, StoragePredicate, TypedValue};

use crate::error::LocusKitError;

use super::{exists, TABLE_NAME};

/// Remove `keys` from the manifest in one transaction. A key the manifest does
/// not hold, or a storage with no manifest, is a no-op; on an error nothing is
/// removed. A typed `ManifestKey` (estate identity and format) is never
/// removed: `InvalidContent`, nothing removed.
///
/// Precondition: LocusKit's declaration is open on `storage` (`open`, or
/// `open_existing(&schema::schema())`); otherwise a storage whose ledger holds
/// LocusKit fails the row write with the refusal (see the module doc).
pub fn remove(storage: &dyn Storage, keys: &[String]) -> Result<(), LocusKitError> {
    if let Some(typed) = keys.iter().find(|key| crate::manifest::ManifestKey::from_str(key).is_some()) {
        return Err(LocusKitError::InvalidContent(format!("manifest key '{typed}' is estate identity and is never removed")));
    }
    if keys.is_empty() || !exists(storage)? {
        return Ok(());
    }
    storage
        .transaction(IsolationLevel::Serializable, &mut |transaction| {
            for key in keys {
                transaction.row_store().delete(
                    TABLE_NAME,
                    &StoragePredicate::Eq(Column::new(TABLE_NAME, "key"), TypedValue::Text(key.clone())),
                )?;
            }
            Ok(())
        })
        .map_err(LocusKitError::Storage)
}
