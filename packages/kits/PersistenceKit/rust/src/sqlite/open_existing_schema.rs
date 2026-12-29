use super::*;

pub(super) fn open_existing_schema(
    storage: &SqliteStorage,
    schema: &SchemaDeclaration,
    check_layout: bool,
) -> StorageResult<()> {
    let _cache_eviction = crate::caching_row_store::TransactionCacheEviction(storage.cache.as_deref());
    schema.validate_table_names()?;
    let mut guard = storage.inner.lock().map_err(|_| StorageError::BackendError {
        underlying: "open_existing: SQLite connection lock poisoned".into(),
    })?;
    if check_layout {
        require_current_storage_layout(&guard.conn)?;
    }
    let version = if main_base_table_exists(&guard.conn, "_storagekit_migrations")? {
        sqlite_ledger_row_version(&guard.conn, &schema.kit_id)?.unwrap_or(0)
    } else {
        0
    };
    crate::storage_layout::require_declared_kit_version(schema, version)?;
    for table in &schema.tables {
        let incomplete = || StorageError::ConstraintViolation {
            detail: format!("frozen schema is incomplete: {}", table.name),
        };
        let mut statement = guard
            .conn
            .prepare(&format!("PRAGMA main.table_xinfo({})", quote_identifier(&table.name)))
            .map_err(|e| map_sql_err(e, &table.name))?;
        let physical: BTreeMap<String, String> = statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?.unwrap_or_default().to_uppercase(),
                ))
            })
            .map_err(|e| map_sql_err(e, &table.name))?
            .collect::<rusqlite::Result<_>>()
            .map_err(|e| map_sql_err(e, &table.name))?;
        let complete = !physical.is_empty()
            && table.columns.iter().all(|column| {
                let stored = physical.get(&column.name).map(String::as_str);
                stored == Some(native_type(column.column_type))
                    || (column.column_type == ColumnType::Json && stored == Some("TEXT"))
            });
        if !complete {
            return Err(incomplete());
        }
    }
    register_table_declarations(&mut guard, schema, false);
    Ok(())
}
