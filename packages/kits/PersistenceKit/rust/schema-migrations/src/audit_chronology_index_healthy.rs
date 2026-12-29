use persistence_kit::{StorageError, StorageResult};
use rusqlite::Connection;

pub(super) fn audit_chronology_index_healthy(
    conn: &Connection,
    name: &str,
    columns: &[&str],
) -> StorageResult<bool> {
    let check = || -> rusqlite::Result<bool> {
        let mut list = conn.prepare(r#"PRAGMA index_list("_storagekit_audit")"#)?;
        let shapes = list.query_map([], |row| {
            Ok((row.get::<_, String>(1)?, row.get::<_, i64>(2)?, row.get::<_, i64>(4)?))
        })?.collect::<rusqlite::Result<Vec<_>>>()?;
        if !shapes.iter().any(|(n, unique, partial)| n == name && *unique == 0 && *partial == 0) {
            return Ok(false);
        }
        let mut info = conn.prepare(&format!(r#"PRAGMA index_xinfo("{name}")"#))?;
        let keys = info.query_map([], |row| {
            Ok((row.get::<_, Option<String>>(2)?, row.get::<_, i64>(3)?,
                row.get::<_, Option<String>>(4)?, row.get::<_, i64>(5)?))
        })?.collect::<rusqlite::Result<Vec<_>>>()?;
        let keys: Vec<_> = keys.iter().filter(|key| key.3 != 0).collect();
        if keys.len() != columns.len() || keys.iter().zip(columns).any(|(key, column)| {
            key.0.as_deref() != Some(*column) || key.1 != 0 || key.2.as_deref() != Some("BINARY")
        }) {
            return Ok(false);
        }
        let projection = std::iter::once("rowid".to_owned())
            .chain(columns.iter().map(|c| format!(r#""{c}""#)))
            .collect::<Vec<_>>().join(", ");
        let indexed = format!(r#"SELECT {projection} FROM "_storagekit_audit" INDEXED BY "{name}""#);
        let table = format!(r#"SELECT {projection} FROM "_storagekit_audit" NOT INDEXED"#);
        let differs: bool = conn.query_row(
            &format!("SELECT EXISTS(SELECT 1 FROM ({indexed} EXCEPT {table})) \
                     OR EXISTS(SELECT 1 FROM ({table} EXCEPT {indexed}))"),
            [], |row| row.get(0),
        )?;
        Ok(!differs)
    };
    check().map_err(|e| StorageError::BackendError { underlying: e.to_string() })
}
