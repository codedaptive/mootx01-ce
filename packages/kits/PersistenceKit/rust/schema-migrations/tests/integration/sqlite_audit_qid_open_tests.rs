use persistence_kit_schema_migrations::{mint_schema_upgrade_admission, upgrade_storage_layout};
use crate::sqlite_support::schema;
use crate::support::ScratchDir;
use persistence_kit::{AuditEvent, BackendConfiguration, EstateConfiguration, SqliteStorage, Storage};
use substrate_types::hlc::HLC;
use uuid::Uuid;

const PRE_SPLIT_HLC_AUDIT_DDL: &str = r#"
CREATE TABLE IF NOT EXISTS "_storagekit_audit" (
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
CREATE INDEX IF NOT EXISTS "_storagekit_audit_row_hlc" ON "_storagekit_audit" ("row_id", "hlc");
CREATE INDEX IF NOT EXISTS "_storagekit_audit_hlc" ON "_storagekit_audit" ("hlc");
"#;

#[test]
fn open_appends_and_reads_qids_on_a_pre_split_hlc_sqlite_audit_table() {
    let scratch = ScratchDir::new("audit_qid_open");
    let path = scratch.file();
    {
        let conn = persistence_kit::sqlite_open_v2(&path, rusqlite::OpenFlags::default()).unwrap().expect("create plain SQLite file");
        conn.execute_batch(PRE_SPLIT_HLC_AUDIT_DDL).expect("create old audit table and indices");
    }
    let estate_id = Uuid::new_v4();
    let row_id = Uuid::new_v4();
    let storage = SqliteStorage::new(EstateConfiguration::new(
        estate_id,
        BackendConfiguration::Sqlite { path, busy_timeout_secs: 5.0 },
    )).expect("construct storage");
    upgrade_storage_layout(&storage, Some(&mint_schema_upgrade_admission())).unwrap();
    storage.open(&schema()).expect("open upgraded audit table");
    let audit = storage.audit_log();
    audit.append(AuditEvent {
        event_id: Uuid::new_v4(),
        estate_uuid: estate_id,
        row_id,
        hlc: HLC { physical_time: 1234, logical_count: 1, node_id: 2 },
        verb: "update".into(),
        before_adjective: None,
        before_operational: None,
        before_provenance: None,
        after_adjective: 0,
        after_operational: 0,
        after_provenance: 0,
        before_lattice_anchor: Some(11),
        after_lattice_anchor: 22,
        before_lattice_qid: Some(12345),
        after_lattice_qid: 67890,
        actor: "test".into(),
        reason: None,
    }).expect("append audit event");
    let events = audit.events_for_row(row_id).expect("read audit events");
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].before_lattice_qid, Some(12345));
    assert_eq!(events[0].after_lattice_qid, 67890);
    storage.close().expect("close storage");
}
