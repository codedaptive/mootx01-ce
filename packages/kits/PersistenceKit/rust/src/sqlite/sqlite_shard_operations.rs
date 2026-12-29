//! The shard's path, DDL, bulk insert, close and file removal.

use super::*;

impl SqliteShard {
    /// The shard's file path.
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Execute shard DDL (`CREATE TABLE ...`).
    pub fn exec(&self, sql: &str) -> StorageResult<()> {
        self.conn.execute_batch(sql).map_err(|e| map_sql_err(e, "<shard ddl>"))
    }

    /// Bulk-insert `rows` into `table`: one transaction, one prepared
    /// statement re-bound per row. Callers pre-sort rows by the table's
    /// primary key so the shard b-tree builds in append order. The table and
    /// column names are validated before they reach the SQL.
    pub fn insert(&self, table: &str, columns: &[&str], rows: &[Vec<TypedValue>]) -> StorageResult<()> {
        if rows.is_empty() {
            return Ok(());
        }
        validate_sql_identifier(table)?;
        for c in columns {
            validate_sql_identifier(c)?;
        }
        let cols = columns.iter().map(|c| format!("\"{c}\"")).collect::<Vec<_>>().join(", ");
        let ph = vec!["?"; columns.len()].join(", ");
        let quoted_table = quote_identifier(table);
        self.conn.execute_batch("BEGIN IMMEDIATE").map_err(|e| map_sql_err(e, table))?;
        let inserted = (|| -> StorageResult<()> {
            let mut stmt = self
                .conn
                .prepare(&format!("INSERT OR REPLACE INTO {quoted_table} ({cols}) VALUES ({ph})"))
                .map_err(|e| map_sql_err(e, table))?;
            for row in rows {
                stmt.execute(params_from_iter(row.iter().map(to_sql))).map_err(|e| map_sql_err(e, table))?;
            }
            Ok(())
        })();
        match inserted {
            Ok(()) => self.conn.execute_batch("COMMIT").map_err(|e| map_sql_err(e, table)),
            Err(e) => {
                let _ = self.conn.execute_batch("ROLLBACK");
                Err(e)
            }
        }
    }

    /// Close the shard connection (after the last insert, before the merge).
    pub fn close(self) -> StorageResult<()> {
        self.conn
            .close()
            .map_err(|(_, e)| StorageError::BackendError { underlying: format!("shard close: {e}") })
    }

    /// Best-effort removal of a merged or abandoned shard file and its WAL
    /// and SHM sidecars.
    pub fn remove_file(path: &str) {
        let _ = std::fs::remove_file(path);
        let _ = std::fs::remove_file(format!("{path}-wal"));
        let _ = std::fs::remove_file(format!("{path}-shm"));
    }
}
