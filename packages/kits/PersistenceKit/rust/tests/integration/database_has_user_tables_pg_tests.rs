use crate::common::TestDatabase;
use persistence_kit::{BackendConfiguration, EstateConfiguration, PostgresStorage, Storage};
use postgres::{Client, NoTls};
use uuid::Uuid;

fn storage_at(db: &TestDatabase) -> PostgresStorage {
    PostgresStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Postgresql {
            connection_string: db.url().to_string(),
            pool_size: 1,
            connection_timeout_secs: 5.0,
            idle_timeout_secs: 30.0,
        },
    )).expect("connect PostgreSQL")
}

#[test]
fn database_has_user_tables_checks_all_user_schemas() {
    for (case, ddl, has_user_tables, moot_empty) in [
        ("empty", "", false, true),
        ("public", "CREATE TABLE public.pk_probe (id integer)", true, true),
        ("partitioned", "CREATE TABLE public.pk_probe (id integer) PARTITION BY RANGE (id)", true, true),
        ("foreign", "CREATE FOREIGN DATA WRAPPER pk_probe_fdw; \
                     CREATE SERVER pk_probe_server FOREIGN DATA WRAPPER pk_probe_fdw; \
                     CREATE FOREIGN TABLE public.pk_probe (id integer) SERVER pk_probe_server", true, true),
        ("analytics", "CREATE SCHEMA analytics; CREATE TABLE analytics.pk_probe (id integer)", true, true),
        ("moot", "CREATE SCHEMA IF NOT EXISTS moot; CREATE TABLE moot.pk_probe (id integer)", true, false),
    ] {
        let Some(db) = TestDatabase::from_env("database_has_user_tables_checks_all_user_schemas") else { return };
        let mut client = Client::connect(db.url(), NoTls).unwrap();
        client.batch_execute(ddl).unwrap();
        let storage = storage_at(&db);
        assert_eq!(storage.database_has_user_tables(), Ok(has_user_tables), "{case}");
        assert_eq!(storage.has_no_tables(), Ok(moot_empty), "{case}");
        storage.close().unwrap();
    }
}

#[test]
fn database_has_user_tables_ignores_views_sequences_and_other_session_temp_tables() {
    let Some(db) = TestDatabase::from_env(
        "database_has_user_tables_ignores_views_sequences_and_other_session_temp_tables",
    ) else { return };
    let mut other = Client::connect(db.url(), NoTls).unwrap();
    other.batch_execute(
        "CREATE VIEW public.pk_view AS SELECT 1 AS id;
         CREATE SEQUENCE public.pk_sequence;
         CREATE TEMP TABLE pk_temp (id integer)",
    ).unwrap();
    let storage = storage_at(&db);
    assert_eq!(storage.database_has_user_tables(), Ok(false));
    storage.close().unwrap();
}

#[test]
fn database_has_user_tables_writes_nothing() {
    let Some(db) = TestDatabase::from_env("database_has_user_tables_writes_nothing") else { return };
    let mut client = Client::connect(db.url(), NoTls).unwrap();
    let storage = storage_at(&db);
    let mut relation_count = || -> i64 {
        client.query_one(
            "SELECT count(*) FROM pg_catalog.pg_class c
             JOIN pg_catalog.pg_namespace n ON n.oid = c.relnamespace
             WHERE n.nspname NOT IN ('pg_catalog', 'information_schema')
               AND n.nspname !~ '^pg_(toast|temp)'",
            &[],
        ).unwrap().get(0)
    };
    let before = relation_count();
    for _ in 0..2 {
        assert_eq!(storage.database_has_user_tables(), Ok(false));
        assert_eq!(relation_count(), before);
    }
    storage.close().unwrap();
}
