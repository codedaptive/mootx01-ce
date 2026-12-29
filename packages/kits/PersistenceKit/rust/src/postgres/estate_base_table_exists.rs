use super::*;

const ESTATE_BASE_TABLE_EXISTS: &str = "SELECT EXISTS (
                SELECT 1 FROM pg_catalog.pg_class c
                JOIN pg_catalog.pg_namespace n ON n.oid = c.relnamespace
                WHERE n.nspname = $1 AND c.relname = $2 AND c.relkind IN ('r', 'p')
            )";

pub(super) fn estate_base_table_exists(client: &mut Client, name: &str) -> StorageResult<bool> {
    note_statement(ESTATE_BASE_TABLE_EXISTS);
    client
        .query_one(ESTATE_BASE_TABLE_EXISTS, &[&ESTATE_SCHEMA_NAME, &name])
        .and_then(|row| row.try_get(0))
        .map_err(|e| map_pg_err(e, name))
}
