//! Over 150 lines: one trait impl block (`DatasetStore for SqliteDatasetStoreShim`), which Rust cannot split across files.

use super::*;

impl DatasetStore for SqliteDatasetStoreShim {
    fn create_dataset(
        &self,
        id: uuid::Uuid,
        schema: &DatasetSchema,
        indexes: &[DatasetIndexDeclaration],
    ) -> StorageResult<()> {
        // Validate all user-supplied column names before touching the connection.
        for col in &schema.columns {
            validate_sql_identifier(&col.name)?;
        }
        for idx in indexes {
            validate_sql_identifier(&idx.column)?;
        }

        // DDL write: takes a `WriteTurn`, so a call from another thread waits
        // for an open bracket instead of running inside it.
        let _turn = self.tx_coord.write_turn();
        let table_name = dataset_table_name(id);
        let mut guard = self.inner.lock().unwrap();
        // Autocommit check around the write (PERSISTENCEKIT_SPEC B-2c).
        guard.run_write(|guard| {

            // Build CREATE TABLE DDL. No COLLATE clause on TEXT columns — SQLite's
            // BINARY collation (the default) is intentionally preserved.
            let mut parts: Vec<String> = Vec::new();
            for col in &schema.columns {
                let mut line = format!("{} {}", quote_identifier(&col.name), dataset_native_type(col.column_type));
                if !col.nullable {
                    line.push_str(" NOT NULL");
                }
                parts.push(line);
            }
            if let Some(pk) = &schema.primary_key_column {
                parts.push(format!("PRIMARY KEY ({})", quote_identifier(pk)));
            }
            let create_sql = format!(
                "CREATE TABLE IF NOT EXISTS {} (\n  {}\n)",
                quote_identifier(&table_name),
                parts.join(",\n  ")
            );
            guard
                .conn
                .execute_batch(&create_sql)
                .map_err(|e| StorageError::BackendError {
                    underlying: format!("create_dataset DDL: {e}"),
                })?;

            // Declare secondary indexes.
            for idx in indexes {
                let unique = if idx.unique { "UNIQUE " } else { "" };
                let idx_name = dataset_index_name(id, &idx.column);
                let idx_sql = format!(
                    "CREATE {unique}INDEX IF NOT EXISTS {} ON {} ({})",
                    quote_identifier(&idx_name),
                    quote_identifier(&table_name),
                    quote_identifier(&idx.column)
                );
                guard
                    .conn
                    .execute_batch(&idx_sql)
                    .map_err(|e| StorageError::BackendError {
                        underlying: format!("create_dataset index DDL: {e}"),
                    })?;
            }
            Ok(())
        })
    }

    fn append_rows(
        &self,
        id: uuid::Uuid,
        rows: &[std::collections::BTreeMap<String, TypedValue>],
    ) -> StorageResult<()> {
        self.inner
            .lock()
            .map_err(|_| StorageError::BackendError {
                underlying: "append_rows: the connection lock is poisoned".into(),
            })?
            .require_activated("append_rows")?;
        if rows.is_empty() {
            return Ok(());
        }

        // Claim the transaction bracket BEFORE touching `inner`: if
        // this locked `inner` first and then blocked waiting for `tx_coord`
        // while a different thread's still-open bracket needed `inner` to
        // close (via its own commit/rollback), the two would deadlock. See
        // `TxCoordinator` for the full isolation rationale.
        self.tx_coord.acquire();
        // Unwind guard: a panic below (the PK pre-sort or a row write) rolls
        // back any level this call opened and releases the bracket, so no
        // other thread's write waits forever on a bracket nobody can close.
        // The normal paths disarm it and release below.
        struct Unwind<'a> {
            inner: &'a Mutex<Inner>,
            coord: &'a TxCoordinator,
            start_depth: usize,
            armed: bool,
        }
        impl Drop for Unwind<'_> {
            fn drop(&mut self) {
                if self.armed {
                    let mut inner = self.inner.lock().unwrap_or_else(|p| p.into_inner());
                    if inner.tx_depth > self.start_depth {
                        inner.nest_rollback();
                    }
                    let depth = inner.tx_depth;
                    drop(inner);
                    // The panic poisoned the connection lock while it was held;
                    // the level is rolled back, so later callers may use it.
                    self.inner.clear_poison();
                    self.coord.release_if_closed(depth);
                }
            }
        }
        let start_depth = match self.inner.lock() {
            Ok(inner) => inner.tx_depth,
            Err(poisoned) => {
                let depth = poisoned.into_inner().tx_depth;
                self.tx_coord.release_if_closed(depth);
                return Err(StorageError::BackendError {
                    underlying: "append_rows: the connection lock is poisoned".into(),
                });
            }
        };
        let mut unwind = Unwind { inner: &self.inner, coord: &self.tx_coord, start_depth, armed: true };

        // Every path below — including early returns from column-identifier
        // validation and the PK lookup, both of which run before
        // `nest_begin` — must release the bracket it just claimed if it
        // never actually opens one (depth unchanged). Running the append
        // under one closure means there is exactly one release site instead
        // of duplicating it at each `?`.
        let outcome = (|| -> StorageResult<()> {
            let table_name = dataset_table_name(id);
            let mut guard = self.inner.lock().unwrap();

            // Validate column names from the first row.
            if let Some(first) = rows.first() {
                for key in first.keys() {
                    validate_sql_identifier(key)?;
                }
            }

            // Recover the declared PK column from PRAGMA table_info for pre-sort.
            let pk_column = dataset_pk_column_for_table(&guard.conn, &table_name)?;

            // Pre-sort ascending by PK when declared, in the dataset sort
            // order (PERSISTENCEKIT_SPEC I-26).
            let mut sorted_rows: Vec<std::collections::BTreeMap<String, TypedValue>> =
                rows.to_vec();
            if let Some(ref pk) = pk_column {
                sorted_rows.sort_by(|a, b| {
                    dataset_sort_cmp(
                        a.get(pk).unwrap_or(&TypedValue::Null),
                        b.get(pk).unwrap_or(&TypedValue::Null),
                    )
                });
            }

            // Batch in a single transaction bracket. Uses Inner::nest_begin /
            // nest_commit / nest_rollback so callers that already hold an outer
            // transaction (depth ≥ 1) get a SAVEPOINT instead of a second BEGIN
            // IMMEDIATE, which would fail on the same connection.
            //
            // Each row reports one insert notification through `Inner::record`,
            // buffered until the outermost COMMIT and dropped on rollback
            // (PERSISTENCEKIT_SPEC B-2a). The autocommit check runs around the batch (B-2c).
            guard.run_write(|inner| {
                inner.nest_begin().map_err(|e| StorageError::BackendError {
                    underlying: format!("append_rows BEGIN: {e}"),
                })?;

                let result = (|| -> StorageResult<()> {
                    for row in &sorted_rows {
                        dataset_insert_row(&inner.conn, &table_name, row)?;
                        if row.is_empty() {
                            continue;
                        }
                        let key = crate::row_key_derivation::dataset_row_key(row);
                        inner.record(PendingNotification::Row(TableChange {
                            table: table_name.clone(),
                            event: StorageEvent::Insert,
                            row_key: Some(key),
                            values: Some(row.clone()),
                            hlc: None,
                            origin: ChangeOrigin::Local,
                            changed_columns: Some(row.keys().cloned().collect()),
                        }));
                    }
                    Ok(())
                })();

                match result {
                    Ok(()) => inner.nest_commit().map_err(|e| match e {
                        StorageError::TransactionEnded { .. } => e,
                        other => StorageError::BackendError {
                            underlying: format!("append_rows COMMIT: {other}"),
                        },
                    }),
                    Err(e) => {
                        inner.nest_rollback();
                        Err(e)
                    }
                }
            })
        })();

        // Release tx_coord ownership once the bracket is fully closed
        // (depth 0). Validation/PK-lookup failures before `nest_begin` and a
        // failed `nest_begin` both leave depth unchanged from whatever it
        // was on entry — `release_if_closed` handles both the top-level
        // (depth back to 0) and same-thread-nested (depth still ≥ 1, owner
        // keeps it) cases correctly.
        unwind.armed = false;
        let depth = self.inner.lock().unwrap().tx_depth;
        self.tx_coord.release_if_closed(depth);

        outcome
    }

    fn query_rows(
        &self,
        id: uuid::Uuid,
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
        columns: Option<&[String]>,
    ) -> StorageResult<Vec<StorageRow>> {
        let table_name = dataset_table_name(id);
        let guard = self.inner.lock().unwrap();

        // Validate and build projection. A non-empty column list is checked
        // against the dataset table's catalog columns (S-190): every name must
        // be a safe identifier and a column the table holds. The identifiers
        // (table, then each column) are checked first, before schema discovery
        // (PRAGMA table_info) runs; the declaration is checked after discovery
        // and before the row SELECT is built. An empty or absent list is a full
        // read and is not checked.
        let projection = match columns {
            Some(cols) if !cols.is_empty() => {
                validate_projected_columns(&table_name, cols, None)?;
                let declared: Option<std::collections::HashSet<String>> =
                    dataset_declared_columns(&guard.conn, &table_name)?.map(|columns| columns.into_keys().collect());
                validate_projected_columns(&table_name, cols, declared.as_ref())?;
                cols.iter().map(|c| format!("\"{c}\"")).collect::<Vec<_>>().join(", ")
            }
            _ => "*".to_string(),
        };

        validate_dataset_text_predicate(&guard.conn, &table_name, predicate)?;

        let mut sql = format!("SELECT {projection} FROM {}", quote_identifier(&table_name));
        let mut binds: Vec<SqlValue> = Vec::new();

        if let Some(pred) = predicate {
            let where_sql = compile_predicate(pred, &mut binds)?;
            sql.push_str(" WHERE ");
            sql.push_str(&where_sql);
        }

        if !order_by.is_empty() {
            let parts: Vec<String> = order_by
                .iter()
                .map(|clause| -> StorageResult<String> {
                    validate_sql_identifier(&clause.column.name)?;
                    let dir = if clause.direction == OrderDirection::Ascending {
                        "ASC"
                    } else {
                        "DESC"
                    };
                    Ok(format!("\"{}\" {}", clause.column.name, dir))
                })
                .collect::<StorageResult<_>>()?;
            sql.push_str(" ORDER BY ");
            sql.push_str(&parts.join(", "));
        }

        if let Some(lim) = limit {
            sql.push_str(&format!(" LIMIT {lim}"));
        }
        if let Some(off) = offset {
            if off > 0 {
                sql.push_str(&format!(" OFFSET {off}"));
            }
        }

        let mut stmt = guard
            .conn
            .prepare_cached(&sql)
            .map_err(|e| StorageError::BackendError {
                underlying: format!("query_rows prepare: {e}"),
            })?;

        // Read rows without a schema type hint (dataset columns are not in
        // the accumulated schema declaration). SQLite affinity drives the
        // TypedValue case: REAL → TypedValue::Float(f64) — f64, never f32.
        let rows = stmt
            .query_map(params_from_iter(binds.iter()), |row| {
                let col_count = row.as_ref().column_count();
                let mut map: std::collections::BTreeMap<String, TypedValue> =
                    std::collections::BTreeMap::new();
                for i in 0..col_count {
                    let col_name = row
                        .as_ref()
                        .column_name(i)
                        .unwrap_or("")
                        .to_string();
                    // kit: None → no declared-type hint; read by SQLite affinity.
                    let val = read_value(
                        row.get_ref(i)?,
                        None,
                        &table_name,
                        &col_name,
                    ).map_err(|_e| {
                        // read_value is StorageError but we're inside a rusqlite closure
                        // that only accepts rusqlite::Error. Convert: the only error case
                        // is CorruptStoredValue, which shouldn't happen without a type hint.
                        rusqlite::Error::InvalidColumnName(col_name.clone())
                    })?;
                    map.insert(col_name, val);
                }
                Ok(StorageRow::new(map))
            })
            .map_err(|e| StorageError::BackendError {
                underlying: format!("query_rows step: {e}"),
            })?
            .filter_map(|r| r.ok())
            .collect();

        Ok(rows)
    }

    fn column_stats(&self, id: uuid::Uuid, column: &str) -> StorageResult<ColumnStats> {
        validate_sql_identifier(column)?;
        let table_name = dataset_table_name(id);
        let guard = self.inner.lock().unwrap();

        // Single aggregate query — five values in one round trip.
        // REAL MIN/MAX → ValueRef::Real(f64) → TypedValue::Float(f64).
        // NULL MIN/MAX (empty or all-null column) → ValueRef::Null → TypedValue::Null.
        let sql = format!(
            r#"SELECT COUNT("{col}"), COUNT(DISTINCT "{col}"), COUNT(*) - COUNT("{col}"), MIN("{col}"), MAX("{col}") FROM {table}"#,
            col = column,
            table = quote_identifier(&table_name)
        );

        guard
            .conn
            .query_row(&sql, [], |row| {
                let count: i64 = row.get(0)?;
                let distinct_count: i64 = row.get(1)?;
                let null_count: i64 = row.get(2)?;
                // MIN/MAX: no type hint → SQLite affinity-driven TypedValue.
                let min = dataset_read_aggregate(row, 3)?;
                let max = dataset_read_aggregate(row, 4)?;
                Ok(ColumnStats {
                    count,
                    distinct_count,
                    null_count,
                    min,
                    max,
                })
            })
            .map_err(|e| StorageError::BackendError {
                underlying: format!("column_stats: {e}"),
            })
    }

    fn drop_dataset(&self, id: uuid::Uuid) -> StorageResult<()> {
        // DDL write: waits for another thread's open bracket, like
        // `create_dataset` and the row writers.
        let _turn = self.tx_coord.write_turn();
        let table_name = dataset_table_name(id);
        let mut guard = self.inner.lock().unwrap();
        // Autocommit check around the write (PERSISTENCEKIT_SPEC B-2c).
        guard.run_write(|guard| {
            guard
                .conn
                .execute_batch(&format!("DROP TABLE IF EXISTS {}", quote_identifier(&table_name)))
                .map_err(|e| StorageError::BackendError {
                    underlying: format!("drop_dataset: {e}"),
                })
        })
    }
}
