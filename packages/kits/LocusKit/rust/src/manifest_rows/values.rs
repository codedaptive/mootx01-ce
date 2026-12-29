use std::collections::BTreeMap;

use persistence_kit::{Storage, TypedValue};

use crate::error::LocusKitError;

use super::{exists, TABLE_NAME};

/// Every manifest row whose key `matching` accepts, by key; empty when the
/// storage holds no manifest. A row whose key or value is not text is skipped
/// (the manifest stores text only).
///
/// Precondition: LocusKit's declaration is open on `storage` (`open`, or
/// `open_existing(&schema::schema())`); otherwise a storage whose ledger holds
/// LocusKit fails the row read with the refusal (see the module doc).
pub fn values(storage: &dyn Storage, matching: &dyn Fn(&str) -> bool) -> Result<BTreeMap<String, String>, LocusKitError> {
    if !exists(storage)? {
        return Ok(BTreeMap::new());
    }
    let rows = storage
        .row_store()
        .query(TABLE_NAME, None, &[], None, None)
        .map_err(LocusKitError::Storage)?;
    Ok(rows
        .into_iter()
        .filter_map(|row| match (row.get("key"), row.get("value")) {
            (Some(TypedValue::Text(key)), Some(TypedValue::Text(value))) if matching(key) => {
                Some((key.clone(), value.clone()))
            }
            _ => None,
        })
        .collect())
}
