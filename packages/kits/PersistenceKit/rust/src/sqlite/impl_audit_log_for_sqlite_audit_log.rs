//! Over 150 lines: one trait impl block (`AuditLog for SqliteAuditLog`), which Rust cannot split across files.

use super::*;

impl AuditLog for SqliteAuditLog {
    fn append(&self, event: AuditEvent) -> StorageResult<()> {
        // Foreign-write gate: wait while another thread owns an open bracket (tx_coordinator).
        let _turn = self.tx_coord.write_turn();
        let mut guard = self.inner.lock().unwrap();
        // Autocommit check around the write (PERSISTENCEKIT_SPEC B-2c).
        guard.run_write(|guard| {
            let sql = format!(
                "INSERT INTO \"_storagekit_audit\" ({AUDIT_COLS}) VALUES ({}) ON CONFLICT(\"event_id\",\"hlc\") DO NOTHING",
                // 20 columns: original 17 + reason + before/after lattice qid
                vec!["?"; 20].join(", ")
            );
            guard
                .conn
                .execute(&sql, params_from_iter(audit_binds(&event)))
                .map_err(|e| map_sql_err(e, "_storagekit_audit"))?;
            Ok(())
        })
    }
    fn append_batch(&self, events: Vec<AuditEvent>) -> StorageResult<()> {
        // Foreign-write gate: wait while another thread owns an open bracket (tx_coordinator).
        let _turn = self.tx_coord.write_turn();
        self.inner
            .lock()
            .map_err(|_| StorageError::BackendError {
                underlying: "append_batch: the connection lock is poisoned".into(),
            })?
            .require_activated("append_batch")?;
        for e in events {
            self.append(e)?;
        }
        Ok(())
    }
    fn iterate(
        &self,
        after: Option<HLC>,
        row_id: Option<RowKey>,
        limit: usize,
    ) -> StorageResult<Vec<AuditEvent>> {
        let guard = self.inner.lock().unwrap();
        let mut sql = format!("SELECT {AUDIT_COLS} FROM \"_storagekit_audit\"");
        let mut binds: Vec<SqlValue> = Vec::new();
        let mut clauses: Vec<String> = Vec::new();
        if let Some(h) = after {
            // Cursor on the full-precision HLC columns, not the packed integer:
            // packed comparison mis-orders same-millisecond bursts
            // (HLC_PACKED_ORDER_UNSOUND). Row-value comparison keeps the cursor
            // exclusive across ties.
            clauses.push(
                "(\"physical_time\", \"logical_count\", \"node_id\") > (?, ?, ?)".into(),
            );
            binds.push(SqlValue::Integer(h.physical_time));
            binds.push(SqlValue::Integer(h.logical_count as i64));
            binds.push(SqlValue::Integer(h.node_id as i64));
        }
        if let Some(r) = row_id {
            clauses.push("\"row_id\" = ?".into());
            binds.push(SqlValue::Text(r.to_string().to_uppercase()));
        }
        if !clauses.is_empty() {
            sql.push_str(&format!(" WHERE {}", clauses.join(" AND ")));
        }
        // SQLite LIMIT is an i64; usize::MAX (the "unbounded" sentinel from
        // events_for_row) overflows it, so map any out-of-range limit to the
        // SQLite "no limit" form (-1).
        let lim: i64 = if limit > i64::MAX as usize {
            -1
        } else {
            limit as i64
        };
        sql.push_str(&format!(
            " ORDER BY \"physical_time\" ASC, \"logical_count\" ASC, \"node_id\" ASC LIMIT {lim}"
        ));
        let mut stmt = guard
            .conn
            .prepare(&sql)
            .map_err(|e| map_sql_err(e, "_storagekit_audit"))?;
        let events = stmt
            .query_map(params_from_iter(binds), decode_audit)
            .map_err(|e| map_sql_err(e, "_storagekit_audit"))?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(|e| map_sql_err(e, "_storagekit_audit"))?;
        Ok(events)
    }
    fn events_for_row(&self, row_id: RowKey) -> StorageResult<Vec<AuditEvent>> {
        self.iterate(None, Some(row_id), usize::MAX)
    }

    fn row_ids_with_audit_verbs(
        &self,
        row_ids: &[RowKey],
        verbs: &[&str],
    ) -> StorageResult<std::collections::HashSet<RowKey>> {
        if row_ids.is_empty() || verbs.is_empty() {
            return Ok(std::collections::HashSet::new());
        }
        // Chunk row_ids into batches of 500 to stay within SQLite's
        // SQLITE_MAX_VARIABLE_NUMBER limit (default 999). Each chunk runs
        // as a separate query; results are unioned into one HashSet.
        const CHUNK_SIZE: usize = 500;
        let verb_placeholders: Vec<String> = (0..verbs.len()).map(|_| "?".to_string()).collect();
        let verb_ph_str = verb_placeholders.join(", ");
        let verb_binds: Vec<SqlValue> = verbs.iter().map(|v| SqlValue::Text(v.to_string())).collect();
        let mut result = std::collections::HashSet::new();
        for chunk in row_ids.chunks(CHUNK_SIZE) {
            let row_placeholders: Vec<String> = (0..chunk.len()).map(|_| "?".to_string()).collect();
            let sql = format!(
                r#"SELECT DISTINCT "row_id" FROM "_storagekit_audit" WHERE "row_id" IN ({}) AND "verb" IN ({})"#,
                row_placeholders.join(", "),
                verb_ph_str,
            );
            let mut binds: Vec<SqlValue> = chunk
                .iter()
                .map(|id| SqlValue::Text(id.to_string().to_uppercase()))
                .collect();
            binds.extend(verb_binds.iter().cloned());
            let guard = self.inner.lock().unwrap();
            let mut stmt = guard
                .conn
                .prepare(&sql)
                .map_err(|e| map_sql_err(e, "_storagekit_audit"))?;
            let covered: std::collections::HashSet<RowKey> = stmt
                .query_map(params_from_iter(binds), |row| {
                    let s: String = row.get(0)?;
                    Ok(s)
                })
                .map_err(|e| map_sql_err(e, "_storagekit_audit"))?
                .filter_map(|res| {
                    res.ok().and_then(|s| Uuid::parse_str(&s).ok())
                })
                .collect();
            result.extend(covered);
        }
        Ok(result)
    }

    fn count(&self) -> StorageResult<usize> {
        let guard = self.inner.lock().unwrap();
        let n: i64 = guard
            .conn
            .query_row(r#"SELECT COUNT(*) FROM "_storagekit_audit""#, [], |r| {
                r.get(0)
            })
            .map_err(|e| map_sql_err(e, "_storagekit_audit"))?;
        Ok(n as usize)
    }
}
