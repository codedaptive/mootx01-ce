
use postgres::{Client, NoTls};

use super::common::TestDatabase;
use super::target_support::{failing_target, successful_target, version_one, TABLE};
use persistence_kit::cache_config::EstateCacheConfig;
use persistence_kit::postgres::{PostgresStorage, ESTATE_SCHEMA_NAME};
use persistence_kit::schema::SchemaDeclaration;
use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage, StorageError};
use uuid::Uuid;

fn fresh_database(test: &str) -> Option<TestDatabase> {
    TestDatabase::from_env(test)
}

fn nil_start_storage(url: &str) -> PostgresStorage {
    let mut config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Postgresql {
            connection_string: url.to_string(),
            pool_size: 1,
            connection_timeout_secs: 5.0,
            idle_timeout_secs: 30.0,
        },
    );
    config.cache_config = EstateCacheConfig::disabled();
    PostgresStorage::new(config).expect("connect postgres")
}

fn seed_version_one(url: &str) {
    nil_start_storage(url).open(&version_one()).expect("seed NilStartKit at version 1");
}

pub(super) struct NilStart {
    pub(super) storage: PostgresStorage,
    pub(super) db: TestDatabase,
}

pub(super) fn open_failing_nil_start(test: &str) -> Option<NilStart> {
    let db = fresh_database(test)?;
    seed_version_one(db.url());
    let storage = nil_start_storage(db.url());
    let opened = crate::admitted::pg(&storage, &failing_target());
    assert!(
        matches!(&opened, Err(StorageError::MigrationFailed { version: 3, reason }) if reason.contains("no_such_column")),
        "the 2 -> 3 hop must fail at version 3 on the injected no_such_column: {opened:?}"
    );
    Some(NilStart { storage, db })
}

pub(super) fn open_successful_nil_start(test: &str) -> Option<NilStart> {
    let db = fresh_database(test)?;
    seed_version_one(db.url());
    let storage = nil_start_storage(db.url());
    crate::admitted::pg(&storage, &successful_target())
        .expect("a nil-start open with two committing hops succeeds");
    Some(NilStart { storage, db })
}

pub(super) fn registered(storage: &PostgresStorage) -> SchemaDeclaration {
    storage.registered_schema_for_test()
        .expect("a declaration is registered after the open")
}

pub(super) fn records_columns(declaration: &SchemaDeclaration) -> Vec<String> {
    declaration
        .tables
        .iter()
        .find(|t| t.name == TABLE)
        .expect("records is registered")
        .columns
        .iter()
        .map(|c| c.name.clone())
        .collect()
}

pub(super) fn physical_records_columns(url: &str) -> Vec<String> {
    let mut client = Client::connect(url, NoTls).expect("connect to the fresh database");
    client
        .query(
            "SELECT column_name::text FROM information_schema.columns \
             WHERE table_schema::text = $1 AND table_name::text = $2 ORDER BY ordinal_position",
            &[&ESTATE_SCHEMA_NAME, &TABLE],
        )
        .expect("read the physical records columns")
        .iter()
        .map(|row| row.get::<_, String>(0))
        .collect()
}
