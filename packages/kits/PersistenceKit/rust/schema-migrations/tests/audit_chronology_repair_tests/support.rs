use persistence_kit::schema::SchemaDeclaration;
use persistence_kit::sqlite::SqliteStorage;
use persistence_kit::storage::{BackendConfiguration, EstateConfiguration};
use rusqlite::config::DbConfig;
use rusqlite::{Connection, OpenFlags};
use uuid::Uuid;
use crate::historical_fixtures;

pub(super) const CHRONO: &str = "_storagekit_audit_chrono";
pub(super) const ROW_CHRONO: &str = "_storagekit_audit_row_chrono";

const CHRONO_COLUMNS: &str = r#"rowid, "physical_time", "logical_count", "node_id""#;
pub(super) const ROW_CHRONO_COLUMNS: &str = r#"rowid, "row_id", "physical_time", "logical_count", "node_id""#;

pub(super) const INDEXES: [(&str, &str); 2] = [(CHRONO, CHRONO_COLUMNS), (ROW_CHRONO, ROW_CHRONO_COLUMNS)];

pub(super) const REPAIR_NOW_MS: i64 = 1_700_000_000_123;

pub(super) const LEGACY_TABLE: &str = r#"CREATE TABLE "_storagekit_audit" (
  "event_id" TEXT NOT NULL,
  "hlc" INTEGER,
  "estate_uuid" TEXT NOT NULL,
  "row_id" TEXT NOT NULL,
  "verb" TEXT NOT NULL,
  "before_adj" INTEGER,
  "before_op" INTEGER,
  "before_pv" INTEGER,
  "after_adj" INTEGER NOT NULL,
  "after_op" INTEGER NOT NULL,
  "after_pv" INTEGER NOT NULL,
  "before_udc" INTEGER,
  "after_udc" INTEGER NOT NULL,
  "before_qid" INTEGER,
  "after_qid" INTEGER NOT NULL DEFAULT 0,
  "actor" TEXT NOT NULL,
  "reason" TEXT,
  PRIMARY KEY ("event_id", "hlc")
)"#;

pub(super) const CHRONO_DDL: &str = r#"CREATE INDEX "_storagekit_audit_chrono" ON "_storagekit_audit" ("physical_time", "logical_count", "node_id")"#;
pub(super) const ROW_CHRONO_DDL: &str = r#"CREATE INDEX "_storagekit_audit_row_chrono" ON "_storagekit_audit" ("row_id", "physical_time", "logical_count", "node_id")"#;

pub(super) struct TempDb(pub(super) String);

impl TempDb {
    pub(super) fn new(tag: &str) -> Self {
        let name = format!("pk_chrono_{tag}_{}.db", Uuid::new_v4().simple());
        Self(std::env::temp_dir().join(name).to_string_lossy().into_owned())
    }
}

impl Drop for TempDb {
    fn drop(&mut self) {
        for suffix in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{suffix}", self.0));
        }
    }
}

pub(super) fn raw(path: &str) -> Connection {
    persistence_kit::sqlite_open_v2(path, OpenFlags::default())
        .expect("SQLite initialization must succeed")
        .expect("raw open")
}

pub(super) fn storage_at(path: &str) -> SqliteStorage {
    SqliteStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.to_owned(), busy_timeout_secs: 5.0 },
    ))
    .expect("the estate file opens with SqliteStorage::new")
}

pub(super) fn audit_schema() -> SchemaDeclaration {
    SchemaDeclaration { kit_id: "PkChronoRepair".into(), version: 1, tables: Vec::new(), indices: Vec::new(), migrations: Vec::new() }
}

pub(super) fn copy_historical_fixture(path: &str, variant: &str) -> Connection {
    std::fs::copy(historical_fixtures::fixture_path(variant), path).expect("copy historical fixture bytes");
    let conn = raw(path);
    historical_fixtures::assert_dqs(&conn, false, "historical consumer reopen");
    conn
}

pub(super) fn dqs_off(conn: &Connection) {
    conn.set_db_config(DbConfig::SQLITE_DBCONFIG_DQS_DML, false).expect("DQS DML off");
    conn.set_db_config(DbConfig::SQLITE_DBCONFIG_DQS_DDL, false).expect("DQS DDL off");
}

pub(super) fn add_components(conn: &Connection, nullable: bool) {
    let definition = if nullable { "INTEGER" } else { "INTEGER NOT NULL DEFAULT 0" };
    for column in ["physical_time", "logical_count", "node_id"] {
        conn.execute_batch(&format!("ALTER TABLE \"_storagekit_audit\" ADD COLUMN \"{column}\" {definition}"))
            .expect("add a component column");
    }
}
