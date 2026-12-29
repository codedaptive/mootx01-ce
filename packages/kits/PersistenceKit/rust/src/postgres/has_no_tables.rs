use super::*;

const HAS_NO_TABLES: &str = "SELECT NOT EXISTS (\
                 SELECT 1 FROM pg_catalog.pg_class c \
                 JOIN pg_catalog.pg_namespace n ON n.oid = c.relnamespace \
                 WHERE c.relkind IN ('r', 'p', 'f') \
                   AND n.nspname = $1\
             )";

pub(super) fn has_no_tables(client: &mut Client) -> StorageResult<bool> {
    note_statement(HAS_NO_TABLES);
    client
        .query_one(HAS_NO_TABLES, &[&ESTATE_SCHEMA_NAME])
        .and_then(|row| row.try_get(0))
        .map_err(|e| map_pg_err(e, "pg_class"))
}
