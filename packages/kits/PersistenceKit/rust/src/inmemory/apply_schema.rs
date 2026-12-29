use super::checked_version::checked_version;
use super::register_declared_indexes::register_declared_indexes;
use super::state::State;
use super::table::Table;
use crate::error::StorageResult;
use crate::schema::SchemaDeclaration;
use crate::storage_layout::require_declared_kit_version;

pub(super) fn apply_schema(state: &mut State, schema: &SchemaDeclaration) -> StorageResult<()> {
    match checked_version(state, schema)? {
        Some(version) => require_declared_kit_version(schema, version),
        None => {
            for table in &schema.tables {
                state.tables.insert(table.name.clone(), Table::new(table.clone()));
            }
            state.ledger_mut().insert(schema.kit_id.clone(), schema.version);
            state.schema_version = state.schema_version.max(schema.version);
            register_declared_indexes(state, &schema.indices);
            Ok(())
        }
    }
}
