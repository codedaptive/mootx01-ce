use rusqlite::types::Value;
use rusqlite::{params, Connection};
use uuid::Uuid;

use super::support::LEGACY_TABLE;


pub(super) const HLC_INDEX: &str = "_storagekit_audit_hlc";
pub(super) const ROW_HLC_INDEX: &str = "_storagekit_audit_row_hlc";
pub(super) const HLC_DDL: &str = r#"CREATE INDEX "_storagekit_audit_hlc" ON "_storagekit_audit" ("hlc")"#;
pub(super) const ROW_HLC_DDL: &str = r#"CREATE INDEX "_storagekit_audit_row_hlc" ON "_storagekit_audit" ("row_id", "hlc")"#;

pub(super) const EPOCH_TEXT: &str = "1970-01-01T00:00:00.000Z";

pub(super) const EPOCH_NOW_REASON: &str = "audit chronology repair now must not format to the epoch sentinel";

pub(super) const BLOB_DDL: &str = r#"CREATE TABLE "_storagekit_blobs" ("key" TEXT PRIMARY KEY NOT NULL, "bytes" BLOB NOT NULL)"#;
pub(super) const OUTER_KEY: &str = "outer_write";

pub(super) fn legacy_without_reason() -> String {
    let ddl = LEGACY_TABLE.replace("  \"reason\" TEXT,\n", "");
    assert!(!ddl.contains("\"reason\""), "the reason column is removed from the legacy table");
    ddl
}

pub(super) fn create_legacy_ledger(conn: &Connection) {
    conn.execute_batch(
        r#"CREATE TABLE "_storagekit_migrations" (
  "kit_id" TEXT NOT NULL,
  "version" INTEGER NOT NULL,
  "applied_at" INTEGER NOT NULL,
  PRIMARY KEY ("kit_id")
)"#,
    )
    .expect("legacy migration ledger");
}

pub(super) fn insert_ledger(conn: &Connection, kit: &str, applied: Value) {
    conn.execute(
        r#"INSERT INTO "_storagekit_migrations" ("kit_id", "version", "applied_at") VALUES (?1, 1, ?2)"#,
        params![kit, applied],
    )
    .expect("insert a ledger row");
}

pub(super) fn applied_at(conn: &Connection) -> Vec<(String, Value)> {
    let mut stmt = conn
        .prepare(r#"SELECT "kit_id", "applied_at" FROM "_storagekit_migrations" ORDER BY "kit_id""#)
        .expect("prepare the ledger read");
    stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, Value>(1)?)))
        .expect("query the ledger")
        .map(|row| row.expect("ledger row"))
        .collect()
}

pub(super) fn audit_index_names(conn: &Connection) -> Vec<String> {
    let mut stmt = conn
        .prepare(r#"SELECT "name" FROM sqlite_master WHERE type = 'index' AND "tbl_name" = '_storagekit_audit' ORDER BY "name""#)
        .expect("prepare the index list");
    stmt.query_map([], |r| r.get::<_, String>(0))
        .expect("query the index list")
        .map(|name| name.expect("index name"))
        .collect()
}

pub(super) fn table_exists(conn: &Connection, name: &str) -> bool {
    conn.query_row(
        "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = ?1",
        params![name],
        |r| r.get::<_, i64>(0),
    )
    .expect("count the table")
        > 0
}

pub(super) fn packed_value(conn: &Connection, event: Uuid) -> Value {
    conn.query_row(
        r#"SELECT "hlc" FROM "_storagekit_audit" NOT INDEXED WHERE "event_id" = ?1"#,
        params![event.to_string()],
        |r| r.get::<_, Value>(0),
    )
    .expect("the stored packed hlc")
}

pub(super) fn file_bytes(path: &str) -> (Vec<u8>, Vec<u8>) {
    let main = std::fs::read(path).expect("read the estate file");
    let wal = std::fs::read(format!("{path}-wal")).unwrap_or_default();
    (main, wal)
}
