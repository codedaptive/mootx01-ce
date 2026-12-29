//! `PgAuditLog`: the AuditLog on per-operation pool checkouts.
//! Over 150 lines: one trait impl block, which Rust keeps whole.

use super::*;

// ─────────────────────────────────────────────────────────────────────
// AuditLog. Per-operation pool checkout.
// ─────────────────────────────────────────────────────────────────────

pub(super) struct PgAuditLog {
    pub(super) pool: Arc<Pool>,
}

impl AuditLog for PgAuditLog {
    fn append(&self, event: AuditEvent) -> StorageResult<()> {
        let mut conn = self.pool.checkout()?;
        // 20 columns: original 17 + reason + before/after lattice qid
        let ph = (1..=20)
            .map(|i| format!("${i}"))
            .collect::<Vec<_>>()
            .join(", ");
        let sql = format!(
            "INSERT INTO \"_storagekit_audit\" ({AUDIT_COLS}) VALUES ({ph}) ON CONFLICT (\"event_id\",\"hlc\") DO NOTHING"
        );
        let params = audit_params(&event);
        conn.get_mut()
            .execute(&sql, &param_refs(&params))
            .map_err(|e| map_pg_err(e, "_storagekit_audit"))?;
        Ok(())
    }
    fn append_batch(&self, events: Vec<AuditEvent>) -> StorageResult<()> {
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
        let mut conn = self.pool.checkout()?;
        let mut sql = format!("SELECT {AUDIT_COLS} FROM \"_storagekit_audit\"");
        let mut binds: Vec<PgParam> = Vec::new();
        let mut clauses: Vec<String> = Vec::new();
        if let Some(h) = after {
            // Cursor on the full-precision HLC columns, not the packed integer:
            // packed comparison mis-orders same-millisecond bursts
            // (HLC_PACKED_ORDER_UNSOUND). Row-value comparison keeps the cursor
            // exclusive across ties.
            binds.push(Box::new(h.physical_time));
            binds.push(Box::new(h.logical_count as i64));
            binds.push(Box::new(h.node_id as i64));
            clauses.push(format!(
                "(\"physical_time\", \"logical_count\", \"node_id\") > (${}, ${}, ${})",
                binds.len() - 2,
                binds.len() - 1,
                binds.len()
            ));
        }
        if let Some(r) = row_id {
            binds.push(Box::new(r.to_string().to_uppercase()));
            clauses.push(format!("\"row_id\" = ${}", binds.len()));
        }
        if !clauses.is_empty() {
            sql.push_str(&format!(" WHERE {}", clauses.join(" AND ")));
        }
        let lim: i64 = if limit > i64::MAX as usize {
            -1
        } else {
            limit as i64
        };
        if lim >= 0 {
            sql.push_str(&format!(
                " ORDER BY \"physical_time\" ASC, \"logical_count\" ASC, \"node_id\" ASC LIMIT {lim}"
            ));
        } else {
            sql.push_str(" ORDER BY \"physical_time\" ASC, \"logical_count\" ASC, \"node_id\" ASC");
        }
        let rows = conn
            .get_mut()
            .query(&sql, &param_refs(&binds))
            .map_err(|e| map_pg_err(e, "_storagekit_audit"))?;
        // Collect through decode_audit's Result — same fail-loud contract as
        // TxAuditLog::iterate (`tx_audit_log.rs`) and the SQLite AuditLog::iterate.
        rows.iter()
            .map(decode_audit)
            .collect::<StorageResult<Vec<_>>>()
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
        // Build a single SQL query:
        //   SELECT DISTINCT "row_id" FROM "_storagekit_audit"
        //   WHERE "row_id" IN ($1,$2,...) AND "verb" IN ($n,...)
        //
        // row_id is stored as uppercase UUID TEXT (matching audit_params).
        // This is the read-side of the LEFT JOIN that
        // tombstoned_rows_without_expunge_audit uses to avoid N per-row
        // events_for_row calls. The _storagekit_audit_row_chrono index covers
        // the row_id filter; the verb filter is a cheap post-scan predicate.
        let mut binds: Vec<PgParam> = row_ids
            .iter()
            .map(|id| -> PgParam { Box::new(id.to_string().to_uppercase()) })
            .collect();
        let row_placeholders: Vec<String> = (1..=row_ids.len())
            .map(|i| format!("${i}"))
            .collect();
        let verb_start = row_ids.len() + 1;
        for v in verbs {
            binds.push(Box::new((*v).to_string()));
        }
        let verb_placeholders: Vec<String> = (verb_start..=verb_start + verbs.len() - 1)
            .map(|i| format!("${i}"))
            .collect();
        let sql = format!(
            r#"SELECT DISTINCT "row_id" FROM "_storagekit_audit" WHERE "row_id" IN ({}) AND "verb" IN ({})"#,
            row_placeholders.join(", "),
            verb_placeholders.join(", "),
        );
        let mut conn = self.pool.checkout()?;
        let rows = conn
            .get_mut()
            .query(&sql, &param_refs(&binds))
            .map_err(|e| map_pg_err(e, "_storagekit_audit"))?;
        // Each matched `row_id` equals one of the bound UUID texts (the IN
        // list), so it parses; the cell itself is read strictly.
        let mut covered = std::collections::HashSet::new();
        for row in &rows {
            let s: String = read_cell(row, 0, "_storagekit_audit", "row_id")?;
            if let Ok(id) = Uuid::parse_str(&s) {
                covered.insert(id);
            }
        }
        Ok(covered)
    }

    fn count(&self) -> StorageResult<usize> {
        let mut conn = self.pool.checkout()?;
        let row = conn
            .get_mut()
            .query_one(r#"SELECT COUNT(*) FROM "_storagekit_audit""#, &[])
            .map_err(|e| map_pg_err(e, "_storagekit_audit"))?;
        read_count(&row, "_storagekit_audit")
    }
}
