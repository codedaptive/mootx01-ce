use crate::audit_table_exists_tests::schema;
use crate::common::TestDatabase;
use persistence_kit::{BackendConfiguration, EstateConfiguration, PostgresStorage, Storage};
use uuid::Uuid;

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
fn audit_table_exists_is_true_on_postgres_straight_after_open() {
    let Some(db) = TestDatabase::from_env("audit_table_exists_is_true_on_postgres_straight_after_open") else { return };
    let storage = postgres_storage(&db, Uuid::new_v4());
    storage.open(&schema()).expect("open schema");
    assert_eq!(storage.audit_table_exists(), Ok(true));
    let mut client = postgres::Client::connect(db.url(), postgres::NoTls).expect("connect catalog client");
    let indexes = audit_indexes(&mut client);
    assert!(indexes.contains(&"_storagekit_audit_row_chrono".to_string()));
    assert!(indexes.contains(&"_storagekit_audit_chrono".to_string()));
    storage.close().expect("close storage");
}
