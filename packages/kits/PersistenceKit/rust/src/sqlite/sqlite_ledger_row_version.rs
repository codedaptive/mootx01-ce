//! A kit's schema-ledger row version, if it has one.

use super::*;

/// The version `_storagekit_migrations` stores for `kit_id`, read strictly
/// from a ledger the caller knows exists: `Ok(None)` when it holds no row for
/// the kit, `Ok(Some(n))` for an INTEGER that fits `i32`. Any other stored
/// storage class is `BackendError` ("... is not an integer: stored as
/// TEXT|REAL|BLOB|NULL", the text the Swift port uses), as is an integer
/// outside `i32` and every statement error (a ledger table without a
/// `version` column fails to prepare). Nothing is coerced to 0 or truncated.
pub fn sqlite_ledger_row_version(conn: &Connection, kit_id: &str) -> StorageResult<Option<i32>> {
    let stored = conn
        .query_row(
            r#"SELECT "version" FROM "_storagekit_migrations" WHERE "kit_id" = ?"#,
            [kit_id],
            |row| row.get::<_, SqlValue>(0),
        )
        .optional()
        .map_err(|e| map_sql_err(e, "_storagekit_migrations"))?;
    let class = match stored {
        None => return Ok(None),
        Some(SqlValue::Integer(v)) => {
            return i32::try_from(v).map(Some).map_err(|_| StorageError::BackendError {
                underlying: format!(
                    "_storagekit_migrations.version for kit {kit_id} is outside the i32 range: {v}"
                ),
            });
        }
        Some(SqlValue::Text(_)) => "TEXT",
        Some(SqlValue::Real(_)) => "REAL",
        Some(SqlValue::Blob(_)) => "BLOB",
        Some(SqlValue::Null) => "NULL",
    };
    Err(StorageError::BackendError {
        underlying: format!(
            "_storagekit_migrations.version for kit {kit_id} is not an integer: stored as {class}"
        ),
    })
}
