//! Over 150 lines: one trait impl block (`RowStore for SqliteRowStore`), which Rust cannot split across files.

use super::*;

impl RowStore for SqliteRowStore {
    fn insert(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
    ) -> StorageResult<RowHandle> {
        // Foreign-write gate: wait while another thread owns an open bracket (tx_coordinator).
        let _turn = self.tx_coord.write_turn();
        // At-rest encryption seam: encrypt the content column and stamp the
        // keyID before binding. No-op for Plaintext mode.
        let values = encrypted_for_write(values, table, &self.encryption_config, self.aead_provider.as_ref())?;
        // Structural content/keyID invariant: after the seam, a content row on
        // an encrypting estate must carry a keyID. Correct encrypting inserts
        // become .blob + keyID here; the guard fires only if the seam failed.
        assert_content_key_id_invariant(&values, table, &self.encryption_config)?;
        // SQL-identifier guard: the table name and all caller-supplied column
        // names reach the INSERT SQL directly. A name containing `"` or `;` can
        // escape double-quote delimiters and alter the query. The shared
        // `validate_sql_identifier` (also used by `query_projected` and the
        // PostgreSQL backend) rejects any name outside `[A-Za-z_][A-Za-z0-9_]*`.
        // The table is validated first, then every column key.
        validate_sql_identifier(table)?;
        for k in values.keys() {
            validate_sql_identifier(k)?;
        }
        let mut guard = self.inner.lock().unwrap();
        // Autocommit check around the write (PERSISTENCEKIT_SPEC B-2c).
        guard.run_write(|guard| {
            let keys: Vec<&String> = values.keys().collect();
            let cols = keys
                .iter()
                .map(|k| format!("\"{k}\""))
                .collect::<Vec<_>>()
                .join(", ");
            let ph = vec!["?"; keys.len()].join(", ");
            let sql = format!("INSERT INTO {} ({cols}) VALUES ({ph})", quote_identifier(table));
            let binds: Vec<SqlValue> = keys.iter().map(|k| to_sql(&values[*k])).collect();
            // prepare_cached: the SQL text for a given (table, column-set) shape is
            // identical across a bulk loop, so the statement parses ONCE and replays
            // from rusqlite's per-connection LRU cache — sqlite3Prepare/RunParser per
            // row was a measured hot spot on 50k-row imports (best-practices §5:
            // prepared statements reused via the kit).
            guard
                .conn
                .prepare_cached(&sql)
                .map_err(|e| map_sql_err(e, table))?
                .execute(params_from_iter(binds))
                .map_err(|e| map_sql_err(e, table))?;
            let key = extract_row_key(guard.schema.as_ref(), table, &values);
            // changedColumns for insert = all written column names.
            let changed_cols: std::collections::HashSet<String> = values.keys().cloned().collect();
            guard.record(PendingNotification::Row(TableChange {
                table: table.to_string(),
                event: StorageEvent::Insert,
                row_key: Some(key),
                values: Some(values),
                hlc: None,
                origin: ChangeOrigin::Local,
                changed_columns: Some(changed_cols),
            }));
            Ok(RowHandle::new(table, key))
        })
    }

    fn upsert(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        conflict_columns: &[String],
    ) -> StorageResult<RowHandle> {
        // Foreign-write gate: wait while another thread owns an open bracket (tx_coordinator).
        let _turn = self.tx_coord.write_turn();
        // At-rest encryption seam: seal this table's protected columns and stamp
        // the keyID before binding, exactly as `insert` and `update` do. Upsert is
        // a content write path in practice: `replicate_full` reads rows back as
        // plaintext and upserts them into the destination, so the seam must cover
        // it here. The destination store seals with its own configured key, so no
        // key crosses a layer boundary. No-op for Plaintext mode and for tables that
        // declare no protected columns.
        let values = encrypted_for_write(values, table, &self.encryption_config, self.aead_provider.as_ref())?;
        // Structural safety net beneath the seam: after sealing, protected
        // text can only remain if the seam could not run.
        assert_content_key_id_invariant(&values, table, &self.encryption_config)?;
        // SQL-identifier guard: validate the table name, all value-map column
        // names, and the conflict-column list before interpolating into the
        // INSERT … ON CONFLICT … DO UPDATE SQL. The table is validated first, then
        // the columns, through the shared `validate_sql_identifier`.
        validate_sql_identifier(table)?;
        for k in values.keys() {
            validate_sql_identifier(k)?;
        }
        for c in conflict_columns {
            validate_sql_identifier(c)?;
        }
        let mut guard = self.inner.lock().unwrap();
        // Autocommit check around the write (PERSISTENCEKIT_SPEC B-2c).
        guard.run_write(|guard| {
            let keys: Vec<&String> = values.keys().collect();
            let cols = keys
                .iter()
                .map(|k| format!("\"{k}\""))
                .collect::<Vec<_>>()
                .join(", ");
            let ph = vec!["?"; keys.len()].join(", ");
            let mut sql = format!("INSERT INTO {} ({cols}) VALUES ({ph})", quote_identifier(table));
            if !conflict_columns.is_empty() {
                let conflict = conflict_columns
                    .iter()
                    .map(|c| format!("\"{c}\""))
                    .collect::<Vec<_>>()
                    .join(", ");
                let updates: Vec<String> = keys
                    .iter()
                    .filter(|k| !conflict_columns.contains(k))
                    .map(|k| format!("\"{k}\" = excluded.\"{k}\""))
                    .collect();
                sql.push_str(&format!(" ON CONFLICT({conflict})"));
                if updates.is_empty() {
                    sql.push_str(" DO NOTHING");
                } else {
                    sql.push_str(&format!(" DO UPDATE SET {}", updates.join(", ")));
                }
            }
            // Pre-read for the column diff and a keyless upsert's fallback row_id.
            // The Mutex serializes this indexed SELECT and the upsert. A read or
            // decode failure must fail the write, not masquerade as an insert.
            // An upsert with no conflict columns does no pre-read, so it leaves
            // the seam armed, as Swift does.
            if !conflict_columns.is_empty() {
                guard.fail_if_disk_full_injected_at_pre_read()?;
            }
            let existing_row = fetch_row_by_conflict_columns(
                &guard.conn, guard.schema.as_ref(), table, &values, conflict_columns)?;
            let binds: Vec<SqlValue> = keys.iter().map(|k| to_sql(&values[*k])).collect();
            // prepare_cached: the SQL text for a given (table, column-set) shape is
            // identical across a bulk loop, so the statement parses ONCE and replays
            // from rusqlite's per-connection LRU cache — sqlite3Prepare/RunParser per
            // row was a measured hot spot on 50k-row imports (best-practices §5:
            // prepared statements reused via the kit).
            let changed = guard
                .conn
                .prepare_cached(&sql)
                .map_err(|e| map_sql_err(e, table))?
                .execute(params_from_iter(binds))
                .map_err(|e| map_sql_err(e, table))?;
            let has_declared_key = guard.schema.as_ref()
                .and_then(|s| s.tables.iter().find(|t| t.name == table))
                .is_some_and(|t| !t.primary_key.is_empty());
            let change_key = if !has_declared_key && decoded_row_id(values.get("row_id")).is_none() {
                if let Some(old) = &existing_row {
                    // Use the stored identity BEFORE an undecodable overwrite (B-11).
                    decoded_row_id(old.get("row_id"))
                } else {
                    Some(extract_row_key(guard.schema.as_ref(), table, &values))
                }
            } else {
                Some(extract_row_key(guard.schema.as_ref(), table, &values))
            };
            // S-76: an unkeyed upsert hit returns a fresh handle but emits no change.
            let key = change_key.unwrap_or_else(Uuid::new_v4);
            let changed_cols: std::collections::HashSet<String> = if let Some(old) = &existing_row {
                // Upsert-as-update: stamp only columns that differ from the stored row.
                values.keys().filter(|col| old.get(*col) != values.get(*col)).cloned().collect()
            } else {
                // Upsert-as-insert: all written columns are new.
                values.keys().cloned().collect()
            };
            // Outcome, not an empty diff, distinguishes DO NOTHING from an
            // identical-value DO UPDATE, which still records one change.
            if changed > 0 {
                if let Some(change_key) = change_key {
                    guard.record(PendingNotification::Row(TableChange {
                        table: table.to_string(),
                        event: StorageEvent::Update,
                        row_key: Some(change_key),
                        values: Some(values),
                        hlc: None,
                        origin: ChangeOrigin::Local,
                        changed_columns: Some(changed_cols),
                    }));
                }
            }
            Ok(RowHandle::new(table, key))
        })
    }

    fn update(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        predicate: &StoragePredicate,
    ) -> StorageResult<usize> {
        // Foreign-write gate: wait while another thread owns an open bracket (tx_coordinator).
        let _turn = self.tx_coord.write_turn();
        // At-rest encryption seam (Mode 2): UPDATE is a protected-text write
        // path, because an SSC-facts write is an UPDATE carrying "ssc_facts"
        // text (PERSISTENCEKIT_SPEC §5, row-crypto protected columns). The seam seals non-empty
        // protected text and stamps keyID; it is a no-op for bitmap/timestamp
        // updates and for the expunge scrub (empty text is exempt). The
        // invariant guard then confirms the seam ran.
        let values =
            encrypted_for_write(values, table, &self.encryption_config, self.aead_provider.as_ref())?;
        assert_content_key_id_invariant(&values, table, &self.encryption_config)?;
        // SQL-identifier guard: validate the table name and all caller-supplied
        // SET column names before interpolating into SQL. A name containing `"`
        // or `;` can escape double-quote delimiters. The table is validated
        // first, then the columns, through the shared `validate_sql_identifier`.
        validate_sql_identifier(table)?;
        for k in values.keys() {
            validate_sql_identifier(k)?;
        }
        let mut guard = self.inner.lock().unwrap();
        validate_text_predicate_columns(table, Some(predicate), |c| table_column_type(guard.schema.as_ref(), table, c))?;
        // Autocommit check around the write (PERSISTENCEKIT_SPEC B-2c).
        guard.run_write(|guard| {
            let keys: Vec<&String> = values.keys().collect();
            let set_clause = keys
                .iter()
                .map(|k| format!("\"{k}\" = ?"))
                .collect::<Vec<_>>()
                .join(", ");
            let mut binds: Vec<SqlValue> = keys.iter().map(|k| to_sql(&values[*k])).collect();
            // Predicate column names are validated inside compile_predicate.
            let where_sql = compile_predicate(predicate, &mut binds)?;
            let sql = format!("UPDATE {} SET {set_clause} WHERE {where_sql}", quote_identifier(table));
            // With no subscription receiving this table's updates now, skip the
            // change building and keep only the written keys; delivery (at
            // commit inside a transaction, at once otherwise) decides whether a
            // subscriber needs key-only changes (B-11).
            if !guard.observers.receives_update(table) {
                let (count, keys) =
                    sqlite_update_unobserved(&guard.conn, guard.schema.as_ref(), table, &sql, binds)?;
                if !keys.is_empty() {
                    guard.record(PendingNotification::UpdatedKeys { table: table.to_string(), keys });
                }
                return Ok(count);
            }
            // The Mutex keeps the pre-read, physical-column probe and UPDATE
            // together. Only a keyed, non-empty pre-read needs RETURNING.
            guard.fail_if_disk_full_injected_at_pre_read()?;
            let pre_rows = fetch_matching_rows_with_values(&guard.conn, guard.schema.as_ref(), table, predicate)?;
            let pk_columns = guard.schema.as_ref()
                .and_then(|s| s.tables.iter().find(|t| t.name == table))
                .map(|t| t.primary_key.as_slice())
                .unwrap_or(&[]);
            let key_column = pk_columns.first().map(String::as_str).unwrap_or("row_id");
            let rewrites_key = values.keys().any(|name| name.eq_ignore_ascii_case(key_column));
            if pre_rows.is_empty() {
                return guard.conn.prepare_cached(&sql)
                    .map_err(|e| map_sql_err(e, table))?
                    .execute(params_from_iter(binds))
                    .map_err(|e| map_sql_err(e, table));
            }
            let excluded = sqlite_update_pairing_exclusions(&guard.conn, table, &values)?;
            let returned = sqlite_update_returned_rows(
                &guard.conn, guard.schema.as_ref(), table, &format!("{sql} RETURNING *"),
                binds, key_column, &excluded,
            )?;
            // A pre-read row records a change when its key resolves: its
            // pre-read key, or, when SET rewrites the key, the paired (else
            // first) returned row's key. Its values are None unless returned
            // rows pair with it unambiguously.
            for (old_key, old_row) in &pre_rows {
                if let Some(change) = sqlite_update_change(
                    table, *old_key, old_row, &values, &returned, &excluded, rewrites_key,
                ) {
                    guard.record(PendingNotification::Row(change));
                }
            }
            let changed = returned.len();
            Ok(changed)
        })
    }

    fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        // Foreign-write gate: wait while another thread owns an open bracket (tx_coordinator).
        let _turn = self.tx_coord.write_turn();
        // SQL-identifier guard: validate the table name before it is
        // interpolated into the DELETE FROM clause. Predicate column names are
        // validated inside compile_predicate.
        validate_sql_identifier(table)?;
        let mut guard = self.inner.lock().unwrap();
        validate_text_predicate_columns(table, Some(predicate), |c| table_column_type(guard.schema.as_ref(), table, c))?;
        // Autocommit check around the write (PERSISTENCEKIT_SPEC B-2c).
        guard.run_write(|guard| {
            // Pre-query row keys before deletion so notifications carry them.
            // The Mutex serializes all operations — no interleaving is possible
            // between this SELECT and the DELETE.
            let matched_keys = fetch_matching_keys(&guard.conn, guard.schema.as_ref(), table, predicate)?;
            let mut binds: Vec<SqlValue> = Vec::new();
            // Predicate column names are validated inside compile_predicate.
            let where_sql = compile_predicate(predicate, &mut binds)?;
            let sql = format!("DELETE FROM {} WHERE {where_sql}", quote_identifier(table));
            // prepare_cached: same statement-reuse rationale as insert/upsert above.
            let changed = guard
                .conn
                .prepare_cached(&sql)
                .map_err(|e| map_sql_err(e, table))?
                .execute(params_from_iter(binds))
                .map_err(|e| map_sql_err(e, table))?;
            for key in matched_keys {
                guard.record(PendingNotification::Row(TableChange {
                    table: table.to_string(),
                    event: StorageEvent::Delete,
                    row_key: Some(key),
                    values: None,
                    hlc: None,
                    origin: ChangeOrigin::Local,
                    // Delete carries no column-level granularity; nil = unknown/all.
                    changed_columns: None,
                }));
            }
            Ok(changed)
        })
    }

    fn query(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        // SQL-identifier guard: validate the table name before it is
        // interpolated into the SELECT FROM clause. Predicate and ORDER BY column
        // names are validated at their respective seams.
        validate_sql_identifier(table)?;
        let guard = self.inner.lock().unwrap();
        validate_text_predicate_columns(table, predicate, |c| table_column_type(guard.schema.as_ref(), table, c))?;
        let mut sql = format!("SELECT * FROM {}", quote_identifier(table));
        let mut binds: Vec<SqlValue> = Vec::new();
        if let Some(p) = predicate {
            // Predicate column names are validated inside compile_predicate.
            // Propagate rejection before SQL is built.
            sql.push_str(&format!(" WHERE {}", compile_predicate(p, &mut binds)?));
        }
        if !order_by.is_empty() {
            // SQL-identifier guard: validate every ORDER BY column name before it
            // is interpolated into the SQL string.
            let parts: Vec<String> = order_by
                .iter()
                .map(|c| {
                    validate_sql_identifier(&c.column.name)?;
                    let dir = match c.direction {
                        OrderDirection::Ascending => "ASC",
                        OrderDirection::Descending => "DESC",
                    };
                    Ok(format!("\"{}\" {dir}", c.column.name))
                })
                .collect::<StorageResult<_>>()?;
            sql.push_str(&format!(" ORDER BY {}", parts.join(", ")));
        }
        if let Some(l) = limit {
            // SQLite LIMIT is a signed 64-bit count. A usize value beyond i64::MAX
            // produces an overflowing SQL literal that SQLite rejects with
            // "datatype mismatch (20)". Clamp to i64::MAX so any out-of-range value
            // becomes a very large but syntactically valid limit rather than an invalid
            // literal.
            let lim: i64 = l.min(i64::MAX as usize) as i64;
            sql.push_str(&format!(" LIMIT {lim}"));
        }
        if let Some(o) = offset {
            if o > 0 {
                sql.push_str(&format!(" OFFSET {o}"));
            }
        }

        // prepare_cached: query SQL for a given (table, predicate-shape) is
        // identical across repeated calls — parse once, replay from the
        // per-connection statement cache (best-practices §5).
        let mut stmt = guard
            .conn
            .prepare_cached(&sql)
            .map_err(|e| map_sql_err(e, table))?;
        let mut col_names: Option<Vec<String>> = None;
        let mut rows = stmt
            .query(params_from_iter(binds))
            .map_err(|e| map_sql_err(e, table))?;
        let mut out: Vec<StorageRow> = Vec::new();
        while let Some(row) = rows.next().map_err(|e| map_sql_err(e, table))? {
            let col_names = col_names.get_or_insert_with(|| {
                row.as_ref().column_names().map(|s| s.to_string()).collect()
            });
            let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
            for (i, name) in col_names.iter().enumerate() {
                let vref = row.get_ref(i).map_err(|e| map_sql_err(e, table))?;
                let kit = table_column_type(guard.schema.as_ref(), table, name);
                // read_value returns Err(CorruptStoredValue) when a TEXT value
                // for a .uuid or .timestamp column cannot be parsed. Propagate
                // so the caller knows the row is unreadable.
                values.insert(name.clone(), read_value(vref, kit, table, name)?);
            }
            // At-rest decryption seam: decrypt the content column when the row
            // carries a matching keyID. No-op for Plaintext mode.
            let values = decrypted_for_read(values, table, &self.encryption_config, self.aead_provider.as_ref())?;
            out.push(StorageRow::new(values));
        }
        Ok(out)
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
        // Empty projection means "no projection" — fall back to SELECT *.
        // `query` validates the table name, so the guard is upheld either way.
        if columns.is_empty() {
            return self.query(table, predicate, order_by, limit, offset);
        }
        let guard = self.inner.lock().unwrap();
        // Projection guard (S-190): the table name and every caller-supplied
        // projection column must be a safe SQL identifier (double-quoting alone
        // is insufficient: a name containing `"` can escape the quoting and
        // alter the query), and every projected column must be one the table's
        // declaration names (columns plus generated columns). A table with no
        // declaration passes the declaration half. This runs before the key
        // metadata below is added to the select list and before any SQL is
        // built, so the store's own keyID is never checked.
        check_projected_read(guard.schema.as_ref(), table, columns)?;
        validate_text_predicate_columns(table, predicate, |c| table_column_type(guard.schema.as_ref(), table, c))?;
        // Build an explicit column list so the omitted columns (notably the
        // content blob) are never read off disk — this is the I/O win the
        // no-blob recall path needs. Column names are validated and quoted identifiers.
        // Key-identifier augmentation: `decrypted_for_read` cannot open a
        // sealed value without the row's keyID, and a caller's projection has
        // no reason to know that. When the projection reads a protected column
        // on an encrypting estate but omits keyID, SELECT it anyway and strip
        // it from the row below — the caller's projection contract is
        // unchanged, and the seam gets what it needs. Without this a projected
        // read returns ciphertext bytes silently, because Blob is a legal
        // TypedValue that a decoder reads as an absent string.
        let injected_key_id = projection_needs_key_id(table, columns, &self.encryption_config);
        let select_list = columns
            .iter()
            .copied()
            .chain(injected_key_id.then_some(KEY_ID_COL))
            .map(|c| format!("\"{c}\""))
            .collect::<Vec<_>>()
            .join(", ");
        let mut sql = format!("SELECT {select_list} FROM {}", quote_identifier(table));
        let mut binds: Vec<SqlValue> = Vec::new();
        if let Some(p) = predicate {
            // Predicate column names are validated inside compile_predicate.
            // Propagate rejection before SQL is built.
            sql.push_str(&format!(" WHERE {}", compile_predicate(p, &mut binds)?));
        }
        if !order_by.is_empty() {
            // SQL-identifier guard: validate every ORDER BY column name before it is
            // interpolated.
            let parts: Vec<String> = order_by
                .iter()
                .map(|c| {
                    validate_sql_identifier(&c.column.name)?;
                    let dir = match c.direction {
                        OrderDirection::Ascending => "ASC",
                        OrderDirection::Descending => "DESC",
                    };
                    Ok(format!("\"{}\" {dir}", c.column.name))
                })
                .collect::<StorageResult<_>>()?;
            sql.push_str(&format!(" ORDER BY {}", parts.join(", ")));
        }
        if let Some(l) = limit {
            // SQLite LIMIT is a signed 64-bit count. A usize value beyond i64::MAX
            // produces an overflowing SQL literal that SQLite rejects with
            // "datatype mismatch (20)". Clamp to i64::MAX so any out-of-range value
            // becomes a very large but syntactically valid limit rather than an invalid
            // literal.
            let lim: i64 = l.min(i64::MAX as usize) as i64;
            sql.push_str(&format!(" LIMIT {lim}"));
        }
        if let Some(o) = offset {
            if o > 0 {
                sql.push_str(&format!(" OFFSET {o}"));
            }
        }

        // prepare_cached: query SQL for a given (table, predicate-shape) is
        // identical across repeated calls — parse once, replay from the
        // per-connection statement cache (best-practices §5).
        let mut stmt = guard
            .conn
            .prepare_cached(&sql)
            .map_err(|e| map_sql_err(e, table))?;
        let mut col_names: Option<Vec<String>> = None;
        let mut rows = stmt
            .query(params_from_iter(binds))
            .map_err(|e| map_sql_err(e, table))?;
        let mut out: Vec<StorageRow> = Vec::new();
        while let Some(row) = rows.next().map_err(|e| map_sql_err(e, table))? {
            let col_names = col_names.get_or_insert_with(|| {
                row.as_ref().column_names().map(|s| s.to_string()).collect()
            });
            let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
            for (i, name) in col_names.iter().enumerate() {
                let vref = row.get_ref(i).map_err(|e| map_sql_err(e, table))?;
                let kit = table_column_type(guard.schema.as_ref(), table, name);
                values.insert(name.clone(), read_value(vref, kit, table, name)?);
            }
            // At-rest decryption seam: decrypt this table's protected columns
            // when the row carries a matching keyID. No-op for Plaintext mode.
            let mut values = decrypted_for_read(values, table, &self.encryption_config, self.aead_provider.as_ref())?;
            // Drop the keyID this query added on the caller's behalf, so a
            // projected read returns exactly the columns that were asked for.
            if injected_key_id {
                values.remove(KEY_ID_COL);
            }
            out.push(StorageRow::new(values));
        }
        Ok(out)
    }

    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> {
        // SQL-identifier guard: validate the table name before it is interpolated
        // into the SELECT COUNT clause. Predicate column names are validated inside
        // compile_predicate.
        validate_sql_identifier(table)?;
        let guard = self.inner.lock().unwrap();
        validate_text_predicate_columns(table, predicate, |c| table_column_type(guard.schema.as_ref(), table, c))?;
        let mut sql = format!("SELECT COUNT(*) FROM {}", quote_identifier(table));
        let mut binds: Vec<SqlValue> = Vec::new();
        if let Some(p) = predicate {
            // Predicate column names are validated inside compile_predicate.
            // Propagate rejection before SQL is built.
            sql.push_str(&format!(" WHERE {}", compile_predicate(p, &mut binds)?));
        }
        let n: i64 = guard
            .conn
            .query_row(&sql, params_from_iter(binds), |r| r.get(0))
            .map_err(|e| map_sql_err(e, table))?;
        Ok(n as usize)
    }

    fn count_grouped(
        &self,
        table: &str,
        group_by: &crate::GroupKey,
        predicate: Option<&StoragePredicate>,
    ) -> StorageResult<Vec<crate::RowGroupCount>> {
        count_grouped_rows(self, table, group_by, predicate)
    }

    /// SQLite-cursor-level override of the `RowStore` default. Iterates the
    /// result set row by row; when `read_value` returns `CorruptStoredValue`
    /// for a column in a row (e.g. a poison timestamp like `+58432-...` that
    /// `parse_iso8601` cannot round-trip), the row is logged to stderr and
    /// skipped rather than aborting the entire scan. Any other error
    /// (engine failure, locking, connectivity) is re-raised immediately.
    ///
    /// This is the correct level to implement skip-and-log for the timestamp
    /// corruption scenario: corruption surfaces inside `read_value` during
    /// the column iteration loop, so the override must operate at the SQLite
    /// cursor level — the default implementation in `RowStore` calls the whole
    /// `query()` and wraps a single top-level error, which only handles the
    /// case where the first corrupt row happens to be the only row.
    ///
    /// Corpus scans (all_drawers, drawers_in_wing, …) call this method so
    /// one bad row does not brick the entire estate. Point-lookups (single-row
    /// fetches by primary key) still call strict `query()`.
    fn query_skip_corrupt(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<(Vec<StorageRow>, usize)> {
        // SQL-identifier guard: validate the table name before it is interpolated
        // into the SELECT FROM clause. Predicate and ORDER BY column names are
        // validated at their respective seams.
        validate_sql_identifier(table)?;
        let guard = self.inner.lock().unwrap();
        validate_text_predicate_columns(table, predicate, |c| table_column_type(guard.schema.as_ref(), table, c))?;
        let mut sql = format!("SELECT * FROM {}", quote_identifier(table));
        let mut binds: Vec<SqlValue> = Vec::new();
        if let Some(p) = predicate {
            // Predicate column names are validated inside compile_predicate.
            // Propagate rejection before SQL is built.
            sql.push_str(&format!(" WHERE {}", compile_predicate(p, &mut binds)?));
        }
        if !order_by.is_empty() {
            // SQL-identifier guard: validate every ORDER BY column name before it is
            // interpolated.
            let parts: Vec<String> = order_by
                .iter()
                .map(|c| {
                    validate_sql_identifier(&c.column.name)?;
                    let dir = match c.direction {
                        OrderDirection::Ascending => "ASC",
                        OrderDirection::Descending => "DESC",
                    };
                    Ok(format!("\"{}\" {dir}", c.column.name))
                })
                .collect::<StorageResult<_>>()?;
            sql.push_str(&format!(" ORDER BY {}", parts.join(", ")));
        }
        if let Some(l) = limit {
            // SQLite LIMIT is a signed 64-bit count. A usize value beyond i64::MAX
            // produces an overflowing SQL literal that SQLite rejects with
            // "datatype mismatch (20)". Clamp to i64::MAX so any out-of-range value
            // becomes a very large but syntactically valid limit rather than an invalid
            // literal.
            let lim: i64 = l.min(i64::MAX as usize) as i64;
            sql.push_str(&format!(" LIMIT {lim}"));
        }
        if let Some(o) = offset {
            if o > 0 {
                sql.push_str(&format!(" OFFSET {o}"));
            }
        }

        // prepare_cached: query SQL for a given (table, predicate-shape) is
        // identical across repeated calls — parse once, replay from the
        // per-connection statement cache (best-practices §5).
        let mut stmt = guard
            .conn
            .prepare_cached(&sql)
            .map_err(|e| map_sql_err(e, table))?;
        let mut rows = stmt
            .query(params_from_iter(binds))
            .map_err(|e| map_sql_err(e, table))?;
        scan_skip_corrupt_rows(self, &guard, &mut rows, table, false)
    }

    /// SQLite-cursor-level override of the `RowStore` projected-skip-corrupt
    /// default. Identical to `query_skip_corrupt` but issues a column-projected
    /// `SELECT col1, col2, …` rather than `SELECT *`, so omitted columns (e.g.
    /// the `content` blob in the no-blob recall path) are never read off disk.
    ///
    /// Rows where `read_value` returns `CorruptStoredValue` for any projected
    /// column (e.g. a poison `filedAt` timestamp) are logged and skipped.
    /// Any other error aborts and re-raises. An empty `columns` slice falls back
    /// to `SELECT *` (matching `query_projected`'s convention).
    fn query_projected_skip_corrupt(
        &self,
        table: &str,
        columns: &[&str],
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<(Vec<StorageRow>, usize)> {
        // `query_skip_corrupt` validates the table name, so the guard is upheld
        // on the empty-projection path as well.
        if columns.is_empty() {
            return self.query_skip_corrupt(table, predicate, order_by, limit, offset);
        }
        let guard = self.inner.lock().unwrap();
        // Projection guard (S-190), the same one `query_projected` runs: safe
        // identifiers first (table, then columns), then every projected column
        // must be declared. A refusal fails the whole read; nothing is skipped
        // or counted. It runs before keyID is added to the select list.
        check_projected_read(guard.schema.as_ref(), table, columns)?;
        validate_text_predicate_columns(table, predicate, |c| table_column_type(guard.schema.as_ref(), table, c))?;
        // Key-identifier augmentation: `decrypted_for_read` cannot open a
        // sealed value without the row's keyID, and a caller's projection has
        // no reason to know that. When the projection reads a protected column
        // on an encrypting estate but omits keyID, SELECT it anyway and strip
        // it from the row below — the caller's projection contract is
        // unchanged, and the seam gets what it needs. Without this a projected
        // read returns ciphertext bytes silently, because Blob is a legal
        // TypedValue that a decoder reads as an absent string.
        let injected_key_id = projection_needs_key_id(table, columns, &self.encryption_config);
        let select_list = columns
            .iter()
            .copied()
            .chain(injected_key_id.then_some(KEY_ID_COL))
            .map(|c| format!("\"{c}\""))
            .collect::<Vec<_>>()
            .join(", ");
        let mut sql = format!("SELECT {select_list} FROM {}", quote_identifier(table));
        let mut binds: Vec<SqlValue> = Vec::new();
        if let Some(p) = predicate {
            // Predicate column names are validated inside compile_predicate.
            // Propagate rejection before SQL is built.
            sql.push_str(&format!(" WHERE {}", compile_predicate(p, &mut binds)?));
        }
        if !order_by.is_empty() {
            // SQL-identifier guard: validate every ORDER BY column name before it is
            // interpolated.
            let parts: Vec<String> = order_by
                .iter()
                .map(|c| {
                    validate_sql_identifier(&c.column.name)?;
                    let dir = match c.direction {
                        OrderDirection::Ascending => "ASC",
                        OrderDirection::Descending => "DESC",
                    };
                    Ok(format!("\"{}\" {dir}", c.column.name))
                })
                .collect::<StorageResult<_>>()?;
            sql.push_str(&format!(" ORDER BY {}", parts.join(", ")));
        }
        if let Some(l) = limit {
            // SQLite LIMIT is a signed 64-bit count. A usize value beyond i64::MAX
            // produces an overflowing SQL literal that SQLite rejects with
            // "datatype mismatch (20)". Clamp to i64::MAX so any out-of-range value
            // becomes a very large but syntactically valid limit rather than an invalid
            // literal.
            let lim: i64 = l.min(i64::MAX as usize) as i64;
            sql.push_str(&format!(" LIMIT {lim}"));
        }
        if let Some(o) = offset {
            if o > 0 {
                sql.push_str(&format!(" OFFSET {o}"));
            }
        }

        // prepare_cached: query SQL for a given (table, predicate-shape) is
        // identical across repeated calls — parse once, replay from the
        // per-connection statement cache (best-practices §5).
        let mut stmt = guard
            .conn
            .prepare_cached(&sql)
            .map_err(|e| map_sql_err(e, table))?;
        let mut rows = stmt
            .query(params_from_iter(binds))
            .map_err(|e| map_sql_err(e, table))?;
        scan_skip_corrupt_rows(self, &guard, &mut rows, table, injected_key_id)
    }

}
