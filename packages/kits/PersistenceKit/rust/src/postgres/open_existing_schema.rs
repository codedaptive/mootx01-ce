use super::*;

pub(super) fn open_existing_schema(
    storage: &PostgresStorage,
    schema: &SchemaDeclaration,
    check_layout: bool,
) -> StorageResult<()> {
    let _cache_eviction = crate::caching_row_store::TransactionCacheEviction(storage.cache.as_deref());
    schema.validate_table_names()?;
    let mut conn = storage.checkout()?;
    let client = conn.get_mut();
    if check_layout {
        require_current_storage_layout(client)?;
    }
    crate::storage_layout::require_declared_kit_version(
        schema,
        read_meta_version_if_present(client, &format!("schema_version:{}", schema.kit_id))?,
    )?;
    for table in &schema.tables {
        let rows = client
            .query(
                "SELECT a.attname::text, format_type(a.atttypid, a.atttypmod) \
                 FROM pg_attribute a JOIN pg_class c ON c.oid = a.attrelid \
                 WHERE a.attrelid = to_regclass($1) AND c.relkind IN ('r', 'p') \
                   AND a.attnum > 0 AND NOT a.attisdropped",
                &[&quote_identifier(&table.name)],
            )
            .map_err(|e| map_pg_err(e, &table.name))?;
        let physical: BTreeMap<String, String> =
            rows.iter().map(|row| (row.get(0), row.get(1))).collect();
        let complete = !physical.is_empty()
            && table.columns.iter().all(|column| {
                physical
                    .get(&column.name)
                    .is_some_and(|stored| stored == catalog_type_name(column.column_type))
            });
        if !complete {
            return Err(StorageError::ConstraintViolation {
                detail: format!("frozen schema is incomplete: {}", table.name),
            });
        }
    }
    let mut registry = storage.schema.lock().map_err(|_| StorageError::BackendError {
        underlying: "open_existing: PostgreSQL schema lock poisoned".into(),
    })?;
    merge_declarations(&mut registry.schema, schema);
    Ok(())
}
