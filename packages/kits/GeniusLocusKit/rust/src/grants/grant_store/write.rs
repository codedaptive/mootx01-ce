// write.rs — GrantStore's direct row writes: `insert` and the `set_budget` test seed.

use std::collections::BTreeMap;
use uuid::Uuid;
use persistence_kit::types::{Column, TypedValue};

use super::super::grant::Grant;
use super::{GrantStore, GrantStoreError};

impl GrantStore {
    /// Insert a grant. The grant's `id` is the primary key; re-inserting
    /// the same id upserts.
    pub fn insert(&self, grant: &Grant) -> Result<(), GrantStoreError> {
        let values = Self::row_from(grant)?;
        self.storage.row_store().upsert(
            "grants",
            values,
            &["id".to_string()],
        )?;
        Ok(())
    }

    /// Directly set the inference budget for a grant to `value`.
    ///
    /// Test helper to seed a specific budget value
    /// without going through the normal issue path. In production, budget
    /// is initialised at issue time and decremented only via `debit_budget`.
    /// Does nothing if the grant is absent.
    pub fn set_budget(&self, id: Uuid, value: f64) -> Result<(), GrantStoreError> {
        // Only update if the grant exists.
        if self.get(id)?.is_none() {
            return Ok(());
        }
        let pred = locus_kit::id_binding::id_eq(Column::new("grants", "id"), &id);
        let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
        values.insert("inference_budget".to_string(), TypedValue::Float(value));
        self.storage.row_store().update("grants", values, &pred)?;
        Ok(())
    }
}
