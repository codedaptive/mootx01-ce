use persistence_kit::{BackendConfiguration, EstateCacheConfig, EstateConfiguration, PostgresStorage, SqliteStorage, Storage};
use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use rusqlite::{Connection, OpenFlags};
use uuid::Uuid;

pub struct ScratchDir(std::path::PathBuf);

impl ScratchDir {
    pub fn new(tag: &str) -> Self {
        let path = std::env::temp_dir().join(format!("{tag}-{}", Uuid::new_v4().simple()));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    pub fn path(&self) -> &std::path::Path {
        &self.0
    }

    pub fn file(&self) -> String {
        self.0.join("estate.sqlite").to_string_lossy().into_owned()
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub fn kit() -> SchemaDeclaration {
    SchemaDeclaration::new("k", 1, vec![])
}

pub const KIT_TABLE: &str = "kit_notes";

pub fn kit_with_table() -> SchemaDeclaration {
    SchemaDeclaration::new("k", 1, vec![TableDeclaration::new(
        KIT_TABLE,
        vec![ColumnDeclaration::text("id")],
        vec!["id".into()],
    )])
}

pub fn assert_reads_only_the_layout_ledger(statements: &[String], ledger: &str, catalog: &str) {
    let ledger_reads = statements.iter().filter(|sql| sql.contains(ledger)).count();
    assert_eq!(ledger_reads, 1, "one layout-ledger read: {statements:?}");
    for sql in statements {
        assert!(sql.trim_start().to_ascii_uppercase().starts_with("SELECT"), "only reads: {sql}");
        assert!(sql.contains(ledger) || sql.contains(catalog), "only the ledger and the catalog: {sql}");
        assert!(!sql.contains("_storagekit_audit") && !sql.contains(KIT_TABLE), "no audit or kit table: {sql}");
    }
}

pub fn sqlite_at(path: &str) -> SqliteStorage {
    let mut config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.to_owned(), busy_timeout_secs: 5.0 },
    );
    config.cache_config = EstateCacheConfig::disabled();
    SqliteStorage::new(config).unwrap()
}

pub const SHORT_NAME_AUDIT: &str = r#"CREATE TABLE "_storagekit_audit" (
  "event_id" TEXT NOT NULL, "hlc" INTEGER, "estate_uuid" TEXT NOT NULL, "row_id" TEXT NOT NULL,
  "verb" TEXT NOT NULL, "before_adj" INTEGER, "before_op" INTEGER, "before_pv" INTEGER,
  "after_adj" INTEGER NOT NULL, "after_op" INTEGER NOT NULL, "after_pv" INTEGER NOT NULL,
  "before_udc" INTEGER, "after_udc" INTEGER NOT NULL, "before_qid" INTEGER,
  "after_qid" INTEGER NOT NULL DEFAULT 0, "actor" TEXT NOT NULL,
  PRIMARY KEY ("event_id", "hlc")
);"#;

pub fn sqlite_raw(path: &str) -> Connection {
    persistence_kit::sqlite_open_v2(path, OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_CREATE)
        .unwrap().unwrap()
}

pub fn sqlite_old_layout(path: &str) {
    let raw = sqlite_raw(path);
    raw.query_row("PRAGMA journal_mode=WAL", [], |row| row.get::<_, String>(0)).unwrap();
    raw.execute_batch(SHORT_NAME_AUDIT).unwrap();
    raw.execute_batch(r#"CREATE TABLE "_storagekit_migrations" (
        "kit_id" TEXT NOT NULL, "version" INTEGER NOT NULL, "applied_at" INTEGER NOT NULL,
        PRIMARY KEY ("kit_id")
    );
    INSERT INTO "_storagekit_migrations" VALUES ('k', 1, 1700000000000);
    INSERT INTO "_storagekit_audit"
      ("event_id", "hlc", "estate_uuid", "row_id", "verb", "after_adj", "after_op", "after_pv", "after_udc", "after_qid", "actor")
      VALUES ('event', 16777216000000001, 'estate', 'row', 'capture', 0, 0, 0, 0, 0, 'tester');"#).unwrap();
}

pub fn file_bytes(path: &str) -> (Vec<u8>, Option<Vec<u8>>) {
    (std::fs::read(path).unwrap(), std::fs::read(format!("{path}-wal")).ok())
}

pub fn pg_at(url: &str) -> PostgresStorage {
    PostgresStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Postgresql {
            connection_string: url.to_owned(), pool_size: 1,
            connection_timeout_secs: 5.0, idle_timeout_secs: 30.0,
        },
    )).unwrap()
}

pub fn pg_client(url: &str) -> postgres::Client {
    postgres::Client::connect(url, postgres::NoTls).unwrap()
}

pub fn pg_seed_audit(url: &str) {
    pg_client(url).batch_execute(r#"INSERT INTO "moot"."_storagekit_audit"
        (event_id, hlc, physical_time, logical_count, node_id, estate_uuid, row_id, verb,
         after_adjective, after_operational, after_provenance, after_lattice_anchor, after_lattice_qid, actor)
        VALUES ('event', 1, 1, 0, 1, 'estate', 'row', 'capture', 0, 0, 0, 0, 0, 'tester')"#).unwrap();
}

pub fn pg_old_layout(url: &str) {
    pg_at(url).open(&kit()).unwrap();
    pg_seed_audit(url);
    pg_client(url).batch_execute(r#"DELETE FROM "moot"."_storagekit_meta"
        WHERE "key" = 'schema_version:persistence-kit-layout';
        ALTER TABLE "moot"."_storagekit_audit" DROP COLUMN "reason""#).unwrap();
}

pub fn pg_state(url: &str) -> Vec<(String, String, String)> {
    pg_client(url).query(r#"SELECT 'meta', row_to_json(t)::text, xmin::text FROM "moot"."_storagekit_meta" t
        UNION ALL SELECT 'audit', row_to_json(t)::text, xmin::text FROM "moot"."_storagekit_audit" t
        ORDER BY 1, 2"#, &[]).unwrap().iter()
        .map(|row| (row.get(0), row.get(1), row.get(2))).collect()
}
