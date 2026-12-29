use persistence_kit::error::StorageError;
use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use persistence_kit::types::TypedValue;
use persistence_kit::storage::{BackendConfiguration, EstateConfiguration};
use persistence_kit::{PostgresStorage, Storage};
use rusqlite::OpenFlags;
use uuid::Uuid;

pub(super) fn kit() -> SchemaDeclaration {
    SchemaDeclaration::new("k", 1, vec![])
}

pub(super) fn assert_attach_reads_legacy_row(storage: &dyn Storage) {
    let schema = SchemaDeclaration::new("k", 1, vec![TableDeclaration::new(
        "legacy",
        vec![ColumnDeclaration::uuid("id")],
        vec!["id".into()],
    )]);
    assert_eq!(storage.open_existing_for_upgrade(&schema), Ok(()));
    assert_eq!(storage.current_schema_version_for("k"), Ok(1));
    let rows = storage.row_store().query("legacy", None, &[], None, None).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].values["id"], TypedValue::Uuid(Uuid::from_u128(42)));
}

pub(super) fn layout_refusal_at_zero() -> StorageError {
    StorageError::StorageLayoutRequiresMigration {
        stored_version: 0,
        current_version: 1,
    }
}

pub(super) const SHORT_NAME_AUDIT: &str = r#"CREATE TABLE "_storagekit_audit" (
  "event_id" TEXT NOT NULL, "hlc" INTEGER, "estate_uuid" TEXT NOT NULL, "row_id" TEXT NOT NULL,
  "verb" TEXT NOT NULL, "before_adj" INTEGER, "before_op" INTEGER, "before_pv" INTEGER,
  "after_adj" INTEGER NOT NULL, "after_op" INTEGER NOT NULL, "after_pv" INTEGER NOT NULL,
  "before_udc" INTEGER, "after_udc" INTEGER NOT NULL, "before_qid" INTEGER,
  "after_qid" INTEGER NOT NULL DEFAULT 0, "actor" TEXT NOT NULL,
  PRIMARY KEY ("event_id", "hlc")
);"#;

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

pub(super) fn sqlite_old_layout(path: &str, audit: &str, layout_row: Option<i64>) {
    let raw = persistence_kit::sqlite_open_v2(path, OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_CREATE)
        .unwrap()
        .unwrap();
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

pub(super) fn file_bytes(path: &str) -> (Vec<u8>, Option<Vec<u8>>) {
    (std::fs::read(path).unwrap(), std::fs::read(format!("{path}-wal")).ok())
}

pub(super) fn sqlite_query(path: &str, sql: &str) -> Vec<(String, String)> {
    let raw = persistence_kit::sqlite_open_v2(path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap().unwrap();
    let mut statement = raw.prepare(sql).unwrap();
    let rows = statement
        .query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)))
        .unwrap();
    rows.map(Result::unwrap).collect()
}

pub(super) fn pg_at(url: &str) -> PostgresStorage {
    PostgresStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Postgresql {
            connection_string: url.to_string(),
            pool_size: 1,
            connection_timeout_secs: 5.0,
            idle_timeout_secs: 30.0,
        },
    ))
    .expect("connect postgres")
}

pub(super) fn pg_client(url: &str) -> postgres::Client {
    postgres::Client::connect(url, postgres::NoTls).expect("probe connection")
}

pub(super) fn pg_old_layout(url: &str) {
    pg_at(url).open(&kit()).expect("kit k opens");
    pg_client(url)
        .batch_execute(
            r#"DELETE FROM "moot"."_storagekit_meta" WHERE "key" = 'schema_version:persistence-kit-layout';
               ALTER TABLE "moot"."_storagekit_audit" DROP COLUMN "reason""#,
        )
        .expect("roll the layout back");
}

pub(super) fn pg_rows(url: &str, sql: &str) -> Vec<(String, String)> {
    pg_client(url).query(sql, &[]).unwrap().iter().map(|row| (row.get(0), row.get(1))).collect()
}

pub(super) fn pg_state(url: &str) -> (Vec<(String, String)>, Vec<(String, String)>) {
    (
        pg_rows(url, r#"SELECT "key", "value" FROM "moot"."_storagekit_meta" ORDER BY "key""#),
        pg_rows(url, "SELECT schemaname::text, tablename::text FROM pg_tables ORDER BY 1, 2"),
    )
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
