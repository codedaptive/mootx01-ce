// legacy_refusal.rs — GrantStore's store-side decode: a row decoded with its
// pre-1.17 refusal resolved against this estate's format stamp.

use std::sync::Arc;
use uuid::Uuid;
use persistence_kit::types::{StorageRow, TypedValue};

use crate::estate_format::{EstateFormatStore, EstateFormatVersion};

use super::super::grant::StoredGrant;
use super::{unconverted_wire_form_fix_it, GrantStore, GrantStoreError};

impl GrantStore {
    /// Decode a row this store read, as `decode_storage_row` does, with the
    /// legacy-form refusal resolved against this estate's format stamp: on an
    /// estate at format 1.17 or later a `LegacyWireForm` becomes
    /// `UnconvertedWireForm`, naming the grant, because upgrade has nothing
    /// left to run. The stamp is read only on that refusal, never on a
    /// readable row. Below 1.17, with no stamp, or with a stamp that does not
    /// read, the refusal keeps the `mootx01 upgrade` fix-it; either way the
    /// grant is refused.
    pub(super) fn decode_stored(&self, row: &StorageRow) -> Result<StoredGrant, GrantStoreError> {
        Self::decode_storage_row(row).map_err(|error| self.resolve_legacy_refusal(row, error))
    }

    /// `error` with a `LegacyWireForm` turned into `UnconvertedWireForm` when
    /// the estate is stamped at 1.17 or later; any other error unchanged.
    /// `decode_storage_row` parses the row id before the JSON columns, so a
    /// legacy refusal always comes from a row with a readable id.
    pub(super) fn resolve_legacy_refusal(&self, row: &StorageRow, error: GrantStoreError) -> GrantStoreError {
        let GrantStoreError::LegacyWireForm { column, .. } = &error else { return error };
        let id = match row.get("id") {
            Some(TypedValue::Text(text)) => Uuid::parse_str(text).ok(),
            _ => None,
        };
        let stamped_1_17 = matches!(
            EstateFormatStore::new(Arc::clone(&self.storage)).read_if_present(),
            Ok(Some(found)) if found >= EstateFormatVersion::V1_17
        );
        match id {
            Some(id) if stamped_1_17 => GrantStoreError::UnconvertedWireForm {
                id,
                column: column.clone(),
                fix_it: unconverted_wire_form_fix_it(&id, column),
            },
            _ => error,
        }
    }
}
