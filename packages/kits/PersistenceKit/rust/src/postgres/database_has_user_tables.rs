use super::*;

pub(super) fn database_has_user_tables(client: &mut Client) -> StorageResult<bool> {
    client
        .query_one(
            "SELECT EXISTS (\
                 SELECT 1 FROM pg_catalog.pg_class c \
                 JOIN pg_catalog.pg_namespace n ON n.oid = c.relnamespace \
                 WHERE c.relkind IN ('r', 'p', 'f') \
                   AND n.nspname NOT IN ('pg_catalog', 'information_schema') \
                   AND n.nspname !~ '^pg_(toast|temp)'\
             )",
            &[],
        )
        .and_then(|row| row.try_get(0))
        .map_err(|e| map_pg_err(e, "pg_class"))
}
