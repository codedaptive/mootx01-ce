use super::*;

impl PostgresSchemaWrite<'_> {
    pub fn run_ladder(
        storage: &PostgresStorage,
        schema: &SchemaDeclaration,
        ladder: impl FnOnce(&mut PostgresSchemaWrite<'_>) -> StorageResult<()>,
    ) -> StorageResult<()> {
        schema.validate_table_names().map_err(|e| e.redacted(&storage.pool.secret_forms))?;
        schema_write_lock(storage, |conn| {
            let new_store = refuse_old_storage_layout(conn.get_mut())?;
            if new_store || meta_row_version(conn.get_mut(), &format!("schema_version:{}", schema.kit_id))?.is_none() {
                return apply_schema_locked(conn, &storage.schema, schema, new_store);
            }
            ladder(&mut PostgresSchemaWrite { conn, registry: &storage.schema, forms: &storage.pool.secret_forms })
        })
    }
}
