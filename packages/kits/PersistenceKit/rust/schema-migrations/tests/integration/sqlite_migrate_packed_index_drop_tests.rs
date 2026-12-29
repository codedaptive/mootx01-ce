use persistence_kit_schema_migrations::{mint_schema_upgrade_admission, upgrade_storage_layout};
use crate::support::ScratchDir;
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage, Storage};
use uuid::Uuid;

#[test]
fn migrate_drops_packed_indices_without_open() {
    let scratch = ScratchDir::new("migrate_packed_index_drop");
    let path = scratch.file();
    {
        let db = persistence_kit::sqlite_open_v2(&path, rusqlite::OpenFlags::default()).unwrap().unwrap();
        db.execute_batch(r#"
CREATE TABLE "_storagekit_audit" (
  "event_id" TEXT NOT NULL,
  "hlc" INTEGER NOT NULL,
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
  "before_qid" INTEGER,
  "after_udc" INTEGER NOT NULL,
  "after_qid" INTEGER NOT NULL,
  "actor" TEXT NOT NULL,
  "reason" TEXT,
  PRIMARY KEY ("event_id", "hlc")
);
CREATE INDEX "_storagekit_audit_row_hlc" ON "_storagekit_audit" ("row_id", "hlc");
CREATE INDEX "_storagekit_audit_hlc" ON "_storagekit_audit" ("hlc");
INSERT INTO "_storagekit_audit"
  ("event_id", "hlc", "estate_uuid", "row_id", "verb", "after_adj", "after_op",
   "after_pv", "after_udc", "after_qid", "actor", "reason")
  VALUES ('event', 1, 'estate', 'row', 'update', 0, 0, 0, 0, 0, 'actor', 'reason');
"#).unwrap();
    }
    let storage = SqliteStorage::new(EstateConfiguration::new(Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.clone(), busy_timeout_secs: 5.0 })).unwrap();
    upgrade_storage_layout(&storage, Some(&mint_schema_upgrade_admission())).expect("upgrade without opening schema");
    storage.close().unwrap();
    let db = persistence_kit::sqlite_open_v2(path, rusqlite::OpenFlags::default()).unwrap().unwrap();
    let table_count: i64 = db.query_row(
        "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = '_storagekit_audit'",
        [], |row| row.get(0)).unwrap();
    assert_eq!(table_count, 1);
    let row_count: i64 = db.query_row("SELECT count(*) FROM _storagekit_audit", [], |row| row.get(0)).unwrap();
    assert_eq!(row_count, 1);
    for name in ["_storagekit_audit_row_hlc", "_storagekit_audit_hlc"] {
        let index_count: i64 = db.query_row(
            "SELECT count(*) FROM sqlite_master WHERE type = 'index' AND name = ?1",
            [name], |row| row.get(0)).unwrap();
        assert_eq!(index_count, 0, "index {name} remains after migrate");
    }
}
