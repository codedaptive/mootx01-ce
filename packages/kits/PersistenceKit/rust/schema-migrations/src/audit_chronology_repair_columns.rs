use persistence_kit::{StorageError, StorageResult};
use rusqlite::Connection;
use rusqlite::{types::ValueRef, OptionalExtension};

pub(super) fn audit_chronology_repair_columns(conn: &Connection) -> StorageResult<Vec<String>> {
    let backend = |e: rusqlite::Error| StorageError::BackendError { underlying: e.to_string() };
    let has_table: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = '_storagekit_audit')",
        [], |row| row.get(0),
    ).map_err(backend)?;
    if !has_table {
        return Err(StorageError::InvalidQuery {
            detail: "missing audit table _storagekit_audit".into(),
        });
    }
    let mut info = conn.prepare(r#"PRAGMA table_info("_storagekit_audit")"#).map_err(backend)?;
    let columns = info.query_map([], |row| row.get::<_, String>(1))
        .map_err(backend)?.collect::<rusqlite::Result<Vec<_>>>().map_err(backend)?;
    let missing: Vec<_> = ["event_id", "hlc", "row_id"]
        .into_iter().filter(|required| !columns.iter().any(|column| column == required))
        .collect();
    if !missing.is_empty() {
        return Err(StorageError::InvalidQuery {
            detail: format!("_storagekit_audit missing required columns: {}", missing.join(", ")),
        });
    }
    drop(info);
    let invalid_packed: Option<String> = conn.query_row(
        r#"SELECT CASE WHEN "hlc" IS NULL THEN 'NULL' ELSE quote("hlc") END FROM "_storagekit_audit" NOT INDEXED WHERE typeof("hlc") != 'integer' ORDER BY rowid LIMIT 1"#,
        [], |row| match row.get_ref(0)? {
            ValueRef::Text(bytes) => Ok(String::from_utf8_lossy(bytes).into_owned()),
            _ => row.get(0),
        },
    ).optional().map_err(backend)?;
    if let Some(text) = invalid_packed {
        return Err(StorageError::CorruptStoredValue {
            table: "_storagekit_audit".into(), column: "hlc".into(), stored_text: text,
        });
    }
    Ok(columns)
}
