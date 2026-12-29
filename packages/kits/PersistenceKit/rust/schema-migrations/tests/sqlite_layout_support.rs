use rusqlite::OpenFlags;
use crate::support::{SHORT_NAME_AUDIT, sqlite_raw};

pub(super) const LONG_NAME_AUDIT: &str = r#"CREATE TABLE "_storagekit_audit" (
  "event_id" TEXT NOT NULL, "hlc" INTEGER, "estate_uuid" TEXT NOT NULL, "row_id" TEXT NOT NULL,
  "verb" TEXT NOT NULL, "before_adjective" INTEGER, "before_operational" INTEGER, "before_provenance" INTEGER,
  "after_adjective" INTEGER NOT NULL, "after_operational" INTEGER NOT NULL, "after_provenance" INTEGER NOT NULL,
  "before_lattice_anchor" INTEGER, "after_lattice_anchor" INTEGER NOT NULL, "before_lattice_qid" INTEGER,
  "after_lattice_qid" INTEGER NOT NULL DEFAULT 0, "actor" TEXT NOT NULL,
  PRIMARY KEY ("event_id", "hlc")
);"#;

const OLD_LEDGER: &str = r#"CREATE TABLE "_storagekit_migrations" (
  "kit_id" TEXT NOT NULL, "version" INTEGER NOT NULL, "applied_at" INTEGER NOT NULL,
  PRIMARY KEY ("kit_id")
);
INSERT INTO "_storagekit_migrations" VALUES ('k', 1, 1700000000000);"#;

pub(super) fn seed_layout(path: &str, audit: &str, layout_row: Option<i64>) {
    let raw = sqlite_raw(path);
    raw.query_row("PRAGMA journal_mode=WAL", [], |row| row.get::<_, String>(0)).unwrap();
    raw.execute_batch(audit).unwrap();
    raw.execute_batch(OLD_LEDGER).unwrap();
    if let Some(version) = layout_row {
        raw.execute(
            r#"INSERT INTO "_storagekit_migrations" VALUES ('persistence-kit-layout', ?1, 1700000000000)"#,
            [version],
        )
        .unwrap();
    }
}

pub(super) fn sqlite_query(path: &str, sql: &str) -> Vec<(String, String)> {
    let raw = persistence_kit::sqlite_open_v2(path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap().unwrap();
    let mut statement = raw.prepare(sql).unwrap();
    let rows = statement
        .query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)))
        .unwrap();
    rows.map(Result::unwrap).collect()
}

pub(super) fn sqlite_snapshot(conn: &rusqlite::Connection) -> Vec<Vec<rusqlite::types::Value>> {
    let read = |sql: &str| {
        let mut stmt = conn.prepare(sql).unwrap();
        let columns = stmt.column_count();
        stmt.query_map([], |row| (0..columns).map(|i| row.get(i)).collect::<rusqlite::Result<Vec<_>>>())
            .unwrap().collect::<rusqlite::Result<Vec<_>>>().unwrap()
    };
    let mut snapshot = read("PRAGMA data_version");
    snapshot.extend(read("PRAGMA schema_version"));
    snapshot.extend(read("SELECT * FROM sqlite_master ORDER BY type, name"));
    for table in read("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name") {
        let rusqlite::types::Value::Text(name) = &table[0] else { panic!("missing table name") };
        snapshot.extend(read(&format!("SELECT * FROM main.\"{}\"", name.replace('"', "\"\""))));
    }
    snapshot
}

pub(super) const OLD_LAYOUTS: [(&str, &str, Option<i64>); 3] = [
    ("no layout row", SHORT_NAME_AUDIT, None),
    ("layout row at 0", SHORT_NAME_AUDIT, Some(0)),
    ("long-name audit, no layout row", LONG_NAME_AUDIT, None),
];
