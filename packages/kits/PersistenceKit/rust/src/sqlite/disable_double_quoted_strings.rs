//! Turn off SQLite's double-quoted string literals on a connection.

use super::*;

/// S-44 / I-1: unresolved quoted identifiers must fail with "no such column"
/// (BackendError, like PostgreSQL 42703), not become literals. These
/// connection settings execute no SQL, so `PRAGMA key` stays the first
/// statement.
pub(super) fn disable_double_quoted_strings(conn: &Connection) -> StorageResult<()> {
    conn.set_db_config(DbConfig::SQLITE_DBCONFIG_DQS_DML, false)
        .map_err(|e| map_sql_err(e, "<sqlite config>"))?;
    conn.set_db_config(DbConfig::SQLITE_DBCONFIG_DQS_DDL, false)
        .map_err(|e| map_sql_err(e, "<sqlite config>"))?;
    Ok(())
}
