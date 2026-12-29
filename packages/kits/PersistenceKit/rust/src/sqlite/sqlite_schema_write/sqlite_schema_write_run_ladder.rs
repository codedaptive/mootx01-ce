use super::*;

impl SqliteSchemaWrite<'_> {
    pub fn run_ladder(
        storage: &SqliteStorage,
        schema: &SchemaDeclaration,
        ladder: impl FnOnce(&mut SqliteSchemaWrite<'_>) -> StorageResult<()>,
    ) -> StorageResult<()> {
        schema.validate_table_names()?;
        schema_write_turn(storage, |inner| {
            refuse_old_storage_layout(&inner.conn, &storage.config)?;
            if has_no_tables(&inner.conn)? || sqlite_ledger_row_version(&inner.conn, &schema.kit_id)?.is_none() {
                return inner.run_write(|inner| apply_schema(inner, schema));
            }
            inner.run_write(|inner| ladder(&mut SqliteSchemaWrite(inner)))
        })
    }
}
