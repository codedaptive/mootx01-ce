//! register_declared_indexes: register a schema's declared indexes on the in-memory tables.

use super::state::State;

pub(super) fn register_declared_indexes(state: &mut State, indices: &[crate::schema::IndexDeclaration]) {
    for index in indices {
        if let Some(table) = state.tables.get_mut(&index.table) {
            table.register_index(&index.name, &index.columns);
        }
    }
}
