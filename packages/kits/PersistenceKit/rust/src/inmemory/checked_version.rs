use super::state::State;
use crate::error::StorageResult;
use crate::schema::SchemaDeclaration;
use crate::storage_layout::refuse_kit_version_conflict;

pub(super) fn checked_version(state: &State, schema: &SchemaDeclaration) -> StorageResult<Option<i32>> {
    let stored = state.kit_schema_versions.as_ref().and_then(|ledger| ledger.get(&schema.kit_id).copied());
    refuse_kit_version_conflict(schema, stored, || {
        Ok(schema.tables.iter().any(|table| state.tables.contains_key(&table.name)))
    })?;
    Ok(stored)
}
