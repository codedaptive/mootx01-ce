use std::sync::Arc;
use persistence_kit::storage::Storage;

use super::{GrantStore, GrantStoreError};
use crate::estate_format::open_refusal_text;
use crate::hydration::open_component;

impl GrantStore {
    /// Construct the store on an open estate's `storage`. An estate that records
    /// the current composite must already hold the `grants` table, else this
    /// returns `GrantStoreError::StorageFailure` with the migration-required
    /// text; any other store gets the table when it is absent.
    pub(crate) fn existing(storage: Arc<dyn Storage>) -> Result<Self, GrantStoreError> {
        open_component(storage.as_ref(), &Self::schema_declaration())
            .map_err(|error| GrantStoreError::StorageFailure(open_refusal_text(&error)))?;
        Ok(GrantStore { storage })
    }
}
