use super::apply_operation::apply_operation;
use super::state::State;
use super::table::Table;
use crate::error::StorageResult;
use crate::schema::SchemaDeclaration;

pub(super) fn apply_migrations_inner(state: &mut State, schema: &SchemaDeclaration) -> StorageResult<usize> {
    let kit_current = state.kit_version(&schema.kit_id);
    if schema.ladder_has_hole(kit_current) {
        return Err(schema.ladder_hole_error(kit_current));
    }
    let mut pending: Vec<_> = schema
        .migrations
        .iter()
        .filter(|m| m.from_version >= kit_current && m.to_version <= schema.version)
        .cloned()
        .collect();
    pending.sort_by_key(|m| m.from_version);
    let hops = pending.len();
    let mut entry_restore_point = (!pending.is_empty()).then(|| state.clone());
    if entry_restore_point.is_some() {
        for table in &schema.tables {
            state.tables.entry(table.name.clone()).or_insert_with(|| Table::new(table.clone()));
        }
    }
    for migration in pending {
        let restore_point = match entry_restore_point.take() {
            Some(entry) => entry,
            None => state.clone(),
        };
        for op in migration.operations {
            if let Err(error) = apply_operation(state, op, migration.to_version) {
                *state = restore_point;
                return Err(error);
            }
        }
        state.ledger_mut().insert(schema.kit_id.clone(), migration.to_version);
        state.schema_version = std::cmp::max(state.schema_version, migration.to_version);
    }
    if state.kit_version(&schema.kit_id) < schema.version {
        state.ledger_mut().insert(schema.kit_id.clone(), schema.version);
        state.schema_version = std::cmp::max(state.schema_version, schema.version);
    }
    Ok(hops)
}
