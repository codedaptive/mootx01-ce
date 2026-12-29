use persistence_kit::{
    BackendConfiguration, ColumnDeclaration, EstateConfiguration, SchemaDeclaration,
    SqliteStorage, Storage, StorageError, TableDeclaration,
};
use uuid::Uuid;

pub(super) const PROBE: &str = "pk_dqs_probe";

pub(super) fn sqlite_config(path: &str) -> EstateConfiguration {
    EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.to_owned(), busy_timeout_secs: 5.0 },
    )
}

pub(super) fn items_schema(kit_id: &str) -> SchemaDeclaration {
    SchemaDeclaration::new(
        kit_id,
        1,
        vec![TableDeclaration::new(
            "items",
            vec![
                ColumnDeclaration::text("id"),
                ColumnDeclaration::text("a"),
                ColumnDeclaration::text("b"),
                ColumnDeclaration::text(PROBE).nullable(),
            ],
            vec!["id".to_owned()],
        )],
    )
}

pub(super) fn drop_probe_column(path: &str, key: Option<&[u8]>) {
    let conn = persistence_kit::sqlite_open_v2(path, rusqlite::OpenFlags::default())
        .expect("SQLite initialization must succeed")
        .expect("raw open");
    if let Some(key) = key {
        let hex: String = key.iter().map(|b| format!("{b:02x}")).collect();
        conn.execute_batch(&format!("PRAGMA key = \"x'{hex}'\";")).expect("key the raw connection");
    }
    conn.execute_batch(&format!(r#"ALTER TABLE "items" DROP COLUMN "{PROBE}""#))
        .expect("drop the probe column");
}

pub(super) fn raw_connection(path: &str) -> rusqlite::Connection {
    persistence_kit::sqlite_open_v2(path, rusqlite::OpenFlags::default())
        .expect("SQLite initialization must succeed")
        .expect("raw open")
}

pub(super) fn first_column(conn: &rusqlite::Connection, sql: &str) -> Vec<String> {
    let mut stmt = conn.prepare(sql).expect("prepare");
    stmt.query_map([], |r| r.get::<_, String>(0))
        .expect("query")
        .map(|r| r.expect("row"))
        .collect()
}

pub(super) fn probe_failure(label: &str, storage: &SqliteStorage) -> Option<String> {
    match Storage::row_store(storage).query_projected("items", &[PROBE], None, &[], None, None) {
        Ok(rows) => Some(format!(
            "{label}: the probe read returned {} row(s); a double-quoted name was read as a string literal (DQS is on)",
            rows.len()
        )),
        Err(StorageError::BackendError { underlying }) if underlying.contains("no such column") => None,
        Err(other) => Some(format!("{label}: expected BackendError naming no such column, got {other:?}")),
    }
}
