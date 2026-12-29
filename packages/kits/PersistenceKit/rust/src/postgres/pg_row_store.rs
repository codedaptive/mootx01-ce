//! `PgRowStore`: the RowStore on per-operation pool checkouts.
//! Over 150 lines: one trait impl block, which Rust keeps whole.

use super::*;

// ─────────────────────────────────────────────────────────────────────
// RowStore. Each method checks out one connection, executes, and returns
// the connection to the pool on drop (via PooledClient's Drop impl).
// This is per-operation granularity for non-transaction calls; within a
// transaction all DML routes through TxRowStore on the bracket connection.
// ─────────────────────────────────────────────────────────────────────

pub(super) struct PgRowStore {
    pub(super) pool: Arc<Pool>,
    pub(super) schema: Arc<Mutex<SharedSchema>>,
    pub(super) observers: Arc<ObserverRegistry>,
    pub(super) encryption_config: EstateEncryptionConfig,
    pub(super) skip_summary_sink: SharedSkipSummarySink,
}

impl RowStore for PgRowStore {
    fn insert(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
    ) -> StorageResult<RowHandle> {
        // Mode 2: encrypt the content column client-side before it reaches
        // Postgres (no-op for Plaintext / FullDatabase).
        let values = encrypted_for_write(values, table, &self.encryption_config, &AesGcmAeadProvider)?;
        assert_content_key_id_invariant(&values, table, &self.encryption_config)?;
        // SQL-identifier guard: validate the table name and all column names from
        // the caller-supplied `values` map before they reach the INSERT column list.
        // The shared `validate_sql_identifier` is the only validator.
        validate_sql_identifier(table)?;
        for k in values.keys() {
            validate_sql_identifier(k)?;
        }
        let mut conn = self.pool.checkout()?;
        let keys: Vec<&String> = values.keys().collect();
        let cols = keys
            .iter()
            .map(|k| format!("\"{k}\""))
            .collect::<Vec<_>>()
            .join(", ");
        let ph = (1..=keys.len())
            .map(|i| format!("${i}"))
            .collect::<Vec<_>>()
            .join(", ");
        let sql = format!("INSERT INTO {} ({cols}) VALUES ({ph})", quote_identifier(table));
        let params: Vec<PgParam> = {
            let schema = self.schema.lock().unwrap();
            keys.iter().map(|k| {
                to_param(&pg_bind_value(schema.schema.as_ref(), table, k, &values[*k], &self.encryption_config))
            }).collect()
        };
        conn.get_mut()
            .execute(&sql, &param_refs(&params))
            .map_err(|e| map_pg_err(e, table))?;
        let schema = self.schema.lock().unwrap();
        let key = extract_row_key(schema.schema.as_ref(), table, &values);
        drop(schema);
        self.observers.emit(&TableChange {
            table: table.to_string(),
            event: StorageEvent::Insert,
            row_key: Some(key),
            values: Some(values),
            hlc: None,
            origin: ChangeOrigin::Local,
            // Postgres backend does not implement pre-read diff; nil = unknown/all.
            changed_columns: None,
        });
        Ok(RowHandle::new(table, key))
    }

    fn upsert(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        conflict_columns: &[String],
    ) -> StorageResult<RowHandle> {
        // Mode 2: seal this table's protected columns client-side and stamp the
        // keyID before they reach Postgres, exactly as insert and update do.
        // A seam covering two of three write verbs was the defect; upsert is a
        // content write path wherever snapshot replication runs.
        let values = encrypted_for_write(values, table, &self.encryption_config, &AesGcmAeadProvider)?;
        // Structural safety net beneath the seam: after sealing, protected text
        // can only remain if the seam could not run.
        assert_content_key_id_invariant(&values, table, &self.encryption_config)?;
        // SQL-identifier guard: validate the table name, all value-map column names,
        // and the conflict-column list before interpolating into the INSERT … ON
        // CONFLICT … DO UPDATE SQL.
        validate_sql_identifier(table)?;
        for k in values.keys() {
            validate_sql_identifier(k)?;
        }
        for c in conflict_columns {
            validate_sql_identifier(c)?;
        }
        let mut conn = self.pool.checkout()?;
        let keys: Vec<&String> = values.keys().collect();
        let schema = self.schema.lock().unwrap();
        let mut key = extract_row_key(schema.schema.as_ref(), table, &values);
        let primary_key = schema.schema.as_ref()
            .and_then(|schema| schema.tables.iter().find(|declaration| declaration.name == table))
            .map(|declaration| declaration.primary_key.as_slice()).unwrap_or(&[]);
        let needs_stored_key = primary_key.is_empty() && !conflict_columns.is_empty()
            && values.get("row_id").and_then(|value| pg_returned_row_key(value, &[], false)).is_none();
        let key_column = if needs_stored_key {
            pg_key_column(conn.get_mut(), schema.schema.as_ref(), table)
                .map_err(|error| map_pg_err(error, table))?
                .map(|(column, _, _)| column)
        } else {
            None
        };
        let params: Vec<PgParam> = keys.iter().map(|k| {
            to_param(&pg_bind_value(schema.schema.as_ref(), table, k, &values[*k], &self.encryption_config))
        }).collect();
        drop(schema);
        let sql = pg_upsert_sql(table, &keys, conflict_columns, needs_stored_key, key_column.as_deref());
        let rows = conn.get_mut().query(&sql, &param_refs(&params))
            .map_err(|error| map_pg_err(error, table))?;
        // One returned row is a write, including identical DO UPDATE values;
        // DO NOTHING returns none and must not notify observers.
        let change_key = if rows.is_empty() {
            None
        } else if needs_stored_key {
            if let Some(returned_key) = pg_returned_changes(&rows, &[], false, table, StorageEvent::Update)?
                .first().and_then(|change| change.row_key) {
                Some(returned_key)
            } else if rows[0].try_get::<_, bool>(1)
                .map_err(|error| map_pg_err(error, table))? {
                None
            } else {
                Some(key)
            }
        } else {
            Some(key)
        };
        if let Some(change_key) = change_key {
            key = change_key;
            self.observers.emit(&TableChange {
                table: table.to_string(),
                event: StorageEvent::Update,
                row_key: Some(key),
                values: Some(values),
                hlc: None,
                origin: ChangeOrigin::Local,
                // PostgreSQL does not compute a column diff; None means unknown/all.
                changed_columns: None,
            });
        }
        // S-76's unkeyed hit returns the fresh insert-rule mint without a change.
        Ok(RowHandle::new(table, key))
    }

    fn update(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        predicate: &StoragePredicate,
    ) -> StorageResult<usize> {
        // At-rest encryption seam (Mode 2): UPDATE is a protected-text write
        // path, because an SSC-facts write is an UPDATE carrying "ssc_facts" text
        // (PERSISTENCEKIT_SPEC §5, row-crypto protected columns). Seals non-empty protected
        // text and stamps keyID; no-op for bitmap/timestamp updates and the
        // expunge scrub.
        let values = encrypted_for_write(values, table, &self.encryption_config, &AesGcmAeadProvider)?;
        assert_content_key_id_invariant(&values, table, &self.encryption_config)?;
        // SQL-identifier guard: validate the table name and all column names from
        // the caller-supplied `values` map before they reach the UPDATE SET clause.
        // The shared `validate_sql_identifier` is the only validator.
        validate_sql_identifier(table)?;
        for k in values.keys() {
            validate_sql_identifier(k)?;
        }
        let mut conn = self.pool.checkout()?;
        let keys: Vec<&String> = values.keys().collect();
        let schema = self.schema.lock().unwrap().schema.clone();
        let mut binds: Vec<TypedValue> = Vec::new();
        let set_clause = keys
            .iter()
            .map(|k| {
                binds.push(pg_bind_value(schema.as_ref(), table, k, &values[*k], &self.encryption_config));
                format!("\"{k}\" = ${}", binds.len())
            })
            .collect::<Vec<_>>()
            .join(", ");
        // Predicate column names are validated through row_where_sql.
        let where_sql = row_where_sql(schema.as_ref(), table, predicate, &mut binds)?;
        let sql = format!(
            "UPDATE {} SET {set_clause} WHERE {where_sql}",
            quote_identifier(table),
        );
        let params: Vec<PgParam> = binds.iter().map(to_param).collect();
        let key_column = pg_key_column(
            conn.get_mut(),
            schema.as_ref(),
            table,
        )
        .map_err(|e| map_pg_err(e, table))?;
        let Some((key_column, primary_key, integer_key)) = key_column else {
            let count = conn
                .get_mut()
                .execute(&sql, &param_refs(&params))
                .map_err(|e| map_pg_err(e, table))?;
            return usize::try_from(count).map_err(|_| StorageError::BackendError {
                underlying: format!("affected-row count {count} exceeds usize for table {table}"),
            });
        };
        let sql = format!("{sql} RETURNING {}", pg_update_returning_list(schema.as_ref(), table, &key_column));
        let rows = conn
            .get_mut()
            .query(&sql, &param_refs(&params))
            .map_err(|e| map_pg_err(e, table))?;
        for change in pg_returned_update_changes(&rows, &primary_key, integer_key, schema.as_ref(), table, &key_column)? {
            self.observers.emit(&change);
        }
        Ok(rows.len())
    }

    fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        // SQL-identifier guard: validate the table name before interpolation.
        // Predicate column names are validated through row_where_sql.
        validate_sql_identifier(table)?;
        let mut conn = self.pool.checkout()?;
        let mut binds: Vec<TypedValue> = Vec::new();
        // Predicate column names are validated through row_where_sql.
        let where_sql = row_where_sql(
            self.schema.lock().unwrap().schema.as_ref(),
            table,
            predicate,
            &mut binds,
        )?;
        let sql = format!("DELETE FROM {} WHERE {where_sql}", quote_identifier(table));
        let params: Vec<PgParam> = binds.iter().map(to_param).collect();
        let key_column = pg_key_column(
            conn.get_mut(),
            self.schema.lock().unwrap().schema.as_ref(),
            table,
        )
        .map_err(|e| map_pg_err(e, table))?;
        let Some((key_column, primary_key, integer_key)) = key_column else {
            let count = conn
                .get_mut()
                .execute(&sql, &param_refs(&params))
                .map_err(|e| map_pg_err(e, table))?;
            return usize::try_from(count).map_err(|_| StorageError::BackendError {
                underlying: format!("affected-row count {count} exceeds usize for table {table}"),
            });
        };
        let sql = format!("{sql} RETURNING {}", quote_identifier(&key_column));
        let rows = conn
            .get_mut()
            .query(&sql, &param_refs(&params))
            .map_err(|e| map_pg_err(e, table))?;
        for change in pg_returned_changes(&rows, &primary_key, integer_key, table, StorageEvent::Delete)? {
            self.observers.emit(&change);
        }
        Ok(rows.len())
    }

    fn query(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        // SQL-identifier guard: validate the table name before it is interpolated
        // into the SELECT FROM clause. Predicate and ORDER BY column names are
        // validated at their respective seams.
        validate_sql_identifier(table)?;
        let mut conn = self.pool.checkout()?;
        let schema = self.schema.lock().unwrap().schema.clone();
        let (sql, binds) = full_row_select(schema.as_ref(), table, predicate, order_by, limit, offset)?;
        let params: Vec<PgParam> = binds.iter().map(to_param).collect();
        let rows = conn
            .get_mut()
            .query(&sql, &param_refs(&params))
            .map_err(|e| map_pg_err(e, table))?;
        Ok(decode_rows(&rows, schema.as_ref(), table, &self.encryption_config, RowReadMode::Strict, false, &self.skip_summary_sink)?.0)
    }

    /// Lenient corpus scan: the same SELECT as `query`, with a row whose value
    /// does not decode skipped and counted, and every readable row returned
    /// (PERSISTENCEKIT_SPEC § lenient scan).
    /// Overrides the trait default, which drops the whole scan on one
    /// unreadable row. `query_skip_corrupt_as_of` reaches it through the
    /// trait default for the present coordinate.
    fn query_skip_corrupt(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<(Vec<StorageRow>, usize)> {
        // SQL-identifier guard, as in `query`.
        validate_sql_identifier(table)?;
        let mut conn = self.pool.checkout()?;
        let schema = self.schema.lock().unwrap().schema.clone();
        let (sql, binds) = full_row_select(schema.as_ref(), table, predicate, order_by, limit, offset)?;
        let params: Vec<PgParam> = binds.iter().map(to_param).collect();
        let rows = conn
            .get_mut()
            .query(&sql, &param_refs(&params))
            .map_err(|e| map_pg_err(e, table))?;
        decode_rows(&rows, schema.as_ref(), table, &self.encryption_config, RowReadMode::SkipCorrupt, false, &self.skip_summary_sink)
    }

    fn query_projected(
        &self,
        table: &str,
        columns: &[&str],
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        // `query` validates the table name, so the guard is upheld on the
        // empty-projection path as well.
        if columns.is_empty() {
            return self.query(table, predicate, order_by, limit, offset);
        }
        // Projection guard (S-190): the table name and every caller-supplied
        // projection column must be a safe identifier (double-quoting alone is
        // insufficient: a name containing `"` can escape the quoting and alter
        // the query) and a column the table's declaration names. It runs before
        // a connection is checked out, before `projected_select` adds keyID to
        // the select list, and before any SQL is issued.
        let schema = self.schema.lock().unwrap().schema.clone();
        check_projected_read(schema.as_ref(), table, columns)?;
        let mut conn = self.pool.checkout()?;
        let (sql, binds, injected_key_id) =
            projected_select(schema.as_ref(), table, columns, &self.encryption_config, predicate, order_by, limit, offset)?;
        let params: Vec<PgParam> = binds.iter().map(to_param).collect();
        let rows = conn
            .get_mut()
            .query(&sql, &param_refs(&params))
            .map_err(|e| map_pg_err(e, table))?;
        Ok(decode_rows(&rows, schema.as_ref(), table, &self.encryption_config, RowReadMode::Strict, injected_key_id, &self.skip_summary_sink)?.0)
    }

    /// Projected lenient scan: the same SELECT as `query_projected`, with a
    /// row whose value does not decode skipped and counted (PERSISTENCEKIT_SPEC
    /// I-3b). An empty projection is a full-row lenient scan, as
    /// `query_projected` reads an empty projection. Overrides the trait
    /// default, which drops the whole scan on one unreadable row.
    fn query_projected_skip_corrupt(
        &self,
        table: &str,
        columns: &[&str],
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<(Vec<StorageRow>, usize)> {
        if columns.is_empty() {
            return self.query_skip_corrupt(table, predicate, order_by, limit, offset);
        }
        // Projection guard (S-190), as in `query_projected`: a refusal fails the
        // whole scan, nothing is skipped or counted.
        let schema = self.schema.lock().unwrap().schema.clone();
        check_projected_read(schema.as_ref(), table, columns)?;
        let mut conn = self.pool.checkout()?;
        let (sql, binds, injected_key_id) =
            projected_select(schema.as_ref(), table, columns, &self.encryption_config, predicate, order_by, limit, offset)?;
        let params: Vec<PgParam> = binds.iter().map(to_param).collect();
        let rows = conn
            .get_mut()
            .query(&sql, &param_refs(&params))
            .map_err(|e| map_pg_err(e, table))?;
        decode_rows(&rows, schema.as_ref(), table, &self.encryption_config, RowReadMode::SkipCorrupt, injected_key_id, &self.skip_summary_sink)
    }

    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> {
        // SQL-identifier guard, as in the transaction-scoped count.
        validate_sql_identifier(table)?;
        let mut conn = self.pool.checkout()?;
        let mut sql = format!("SELECT COUNT(*) FROM {}", quote_identifier(table));
        let mut binds: Vec<TypedValue> = Vec::new();
        if let Some(p) = predicate {
            // Predicate column names are validated through row_where_sql.
            // Propagate rejection before adding the predicate to the statement.
            sql.push_str(&format!(" WHERE {}", row_where_sql(
                self.schema.lock().unwrap().schema.as_ref(),
                table,
                p,
                &mut binds,
            )?));
        }
        let params: Vec<PgParam> = binds.iter().map(to_param).collect();
        let row = conn
            .get_mut()
            .query_one(&sql, &param_refs(&params))
            .map_err(|e| map_pg_err(e, table))?;
        read_count(&row, table)
    }

    fn count_grouped(
        &self,
        table: &str,
        group_by: &crate::GroupKey,
        predicate: Option<&StoragePredicate>,
    ) -> StorageResult<Vec<crate::RowGroupCount>> {
        let schema = self.schema.lock().unwrap().schema.clone();
        pg_count_grouped(schema.as_ref(), &self.encryption_config, table, group_by, predicate, |sql, params| {
            self.pool.checkout()?.get_mut().query(sql, &param_refs(params)).map_err(|e| map_pg_err(e, table))
        })
    }
}
