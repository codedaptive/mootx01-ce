//! Setup for the DQS-off tests: the configuration, the `items` and `things` schemas, the raw connection and the probe read.

use super::*;

/// A column the `items` declaration names and the physical table lacks: the
/// fixture drops it from the file after the open (`drop_probe_column`). A read
/// of a declared name passes the projection check (S-190), so the read reaches
/// SQLite. Under the DQS fallback it reads as the string `'pk_dqs_probe'`; with
/// DQS off it fails with `no such column`.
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

/// Physically drop the probe column from `items` on the file at `path`, so the
/// declaration names a column the table lacks. `key` is the whole-file key of a
/// keyed estate; a plaintext file takes `None`. The raw connection is keyed the
/// way the storage keys its own: `PRAGMA key` is its first statement.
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

pub(super) fn things_schema(kit_id: &str) -> SchemaDeclaration {
    SchemaDeclaration::new(
        kit_id,
        1,
        vec![TableDeclaration::new(
            "things",
            vec![ColumnDeclaration::uuid("id"), ColumnDeclaration::text("name")],
            vec!["id".to_owned()],
        )],
    )
}

pub(super) fn raw_connection(path: &str) -> rusqlite::Connection {
    persistence_kit::sqlite_open_v2(path, rusqlite::OpenFlags::default())
        .expect("SQLite initialization must succeed")
        .expect("raw open")
}

/// Probe a read of `items` naming `PROBE`, a declared column the caller has
/// dropped physically (`drop_probe_column`). Returns `None` when the database
/// refuses it with `no such column`, and the failure text otherwise.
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
