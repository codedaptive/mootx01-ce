use persistence_kit_schema_migrations::{mint_schema_upgrade_admission, upgrade_storage_layout};
use super::pg_support::kit as schema;
use persistence_kit::pg_test_support::TestDatabase;
use persistence_kit::{AuditEvent, BackendConfiguration, EstateConfiguration, PostgresStorage, Storage};
use substrate_types::hlc::HLC;
use uuid::Uuid;

const PRE_QID_AUDIT_DDL: &str = r#"
CREATE SCHEMA IF NOT EXISTS "moot";
CREATE TABLE IF NOT EXISTS "moot"."_storagekit_audit" (
  "event_id" TEXT NOT NULL,
  "hlc" BIGINT NOT NULL,
  "physical_time" BIGINT NOT NULL,
  "logical_count" BIGINT NOT NULL,
  "node_id" BIGINT NOT NULL,
  "estate_uuid" TEXT NOT NULL,
  "row_id" TEXT NOT NULL,
  "verb" TEXT NOT NULL,
  "before_adjective" BIGINT,
  "before_operational" BIGINT,
  "before_provenance" BIGINT,
  "after_adjective" BIGINT NOT NULL,
  "after_operational" BIGINT NOT NULL,
  "after_provenance" BIGINT NOT NULL,
  "before_lattice_anchor" BIGINT,
  "after_lattice_anchor" BIGINT NOT NULL,
  "actor" TEXT NOT NULL,
  PRIMARY KEY ("event_id", "hlc")
);
CREATE INDEX IF NOT EXISTS "_storagekit_audit_row_hlc" ON "moot"."_storagekit_audit" ("row_id", "hlc");
"#;

fn postgres_storage(db: &TestDatabase, estate_id: Uuid) -> PostgresStorage {
    PostgresStorage::new(EstateConfiguration::new(
        estate_id,
        BackendConfiguration::Postgresql {
            connection_string: db.url().to_string(),
            pool_size: 1,
            connection_timeout_secs: 5.0,
            idle_timeout_secs: 30.0,
        },
    )).expect("connect PostgreSQL")
}

fn audit_indexes(client: &mut postgres::Client) -> Vec<String> {
    client.query(
        "SELECT indexname::text FROM pg_indexes WHERE schemaname = 'moot' AND tablename = '_storagekit_audit'",
        &[],
    ).expect("read audit indexes").iter().map(|row| row.get(0)).collect()
}

#[test]
fn upgrade_drops_the_packed_row_hlc_index_on_postgres() {
    let Some(db) = TestDatabase::from_env("upgrade_drops_the_packed_row_hlc_index_on_postgres") else { return };
    let estate_id = Uuid::new_v4();
    let storage = postgres_storage(&db, estate_id);
    storage.open(&schema()).expect("open schema");
    let mut client = postgres::Client::connect(db.url(), postgres::NoTls).expect("connect catalog client");
    client.batch_execute(
        "CREATE INDEX \"_storagekit_audit_row_hlc\" ON \"moot\".\"_storagekit_audit\" (\"row_id\", \"hlc\")",
    ).expect("create old packed index");
    assert!(audit_indexes(&mut client).contains(&"_storagekit_audit_row_hlc".to_string()));
    storage.close().expect("close first storage");
    drop(storage);

    let reopened = postgres_storage(&db, estate_id);
    client.batch_execute("DELETE FROM moot._storagekit_meta WHERE key = 'schema_version:persistence-kit-layout'").unwrap();
    upgrade_storage_layout(&reopened, Some(&mint_schema_upgrade_admission())).expect("upgrade schema");
    let indexes = audit_indexes(&mut client);
    assert!(!indexes.contains(&"_storagekit_audit_row_hlc".to_string()));
    assert!(indexes.contains(&"_storagekit_audit_row_chrono".to_string()));
    assert!(indexes.contains(&"_storagekit_audit_chrono".to_string()));
    reopened.close().expect("close reopened storage");
}

#[test]
fn upgrade_adds_the_lattice_qid_columns_to_a_pre_qid_postgres_audit_table() {
    let Some(db) = TestDatabase::from_env("upgrade_adds_the_lattice_qid_columns_to_a_pre_qid_postgres_audit_table") else { return };
    let mut client = postgres::Client::connect(db.url(), postgres::NoTls).expect("connect catalog client");
    client.batch_execute(PRE_QID_AUDIT_DDL).expect("create old audit table");

    let estate_id = Uuid::new_v4();
    let row_id = Uuid::new_v4();
    let storage = postgres_storage(&db, estate_id);
    upgrade_storage_layout(&storage, Some(&mint_schema_upgrade_admission())).unwrap();
    storage.open(&schema()).expect("open upgraded audit table");
    let audit = storage.audit_log();
    let result = audit.append(AuditEvent {
        event_id: Uuid::new_v4(),
        estate_uuid: estate_id,
        row_id,
        hlc: HLC { physical_time: 1_790_000_000_000, logical_count: 0, node_id: 1 },
        verb: "reanchor".into(),
        before_adjective: None,
        before_operational: None,
        before_provenance: None,
        after_adjective: 0,
        after_operational: 0,
        after_provenance: 0,
        before_lattice_anchor: Some(10),
        after_lattice_anchor: 20,
        before_lattice_qid: Some(123),
        after_lattice_qid: 456,
        actor: "test".into(),
        reason: None,
    });
    assert!(result.is_ok(), "append after opening old audit table: {result:?}");
    let events = audit.events_for_row(row_id).expect("read audit events");
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].before_lattice_qid, Some(123));
    assert_eq!(events[0].after_lattice_qid, 456);
    storage.close().expect("close storage");
}
