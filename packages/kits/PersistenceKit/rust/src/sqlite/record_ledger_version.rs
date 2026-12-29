use super::*;

pub fn record_ledger_version(conn: &Connection, kit_id: &str, version: i32) -> StorageResult<()> {
    conn.execute(
        r#"INSERT INTO "_storagekit_migrations" ("kit_id", "version", "applied_at") VALUES (?, ?, ?)
           ON CONFLICT("kit_id") DO UPDATE SET "version" = excluded.version, "applied_at" = excluded.applied_at"#,
        params_from_iter(vec![
            SqlValue::Text(kit_id.to_string()),
            SqlValue::Integer(i64::from(version)),
            SqlValue::Text(format_iso8601(chrono::Utc::now().timestamp_millis())),
        ]),
    )
    .map_err(|e| StorageError::BackendError {
        underlying: format!("record version: {e}"),
    })
    .map(|_| ())
}
