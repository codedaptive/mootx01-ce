// codechi:test zit
//! A reopen with a new estate ID, and concurrent opens, share one estate schema.

use crate::common;
use common::TestDatabase;
use persistence_kit::{BackendConfiguration, EstateConfiguration, PostgresStorage, Storage};
use std::sync::{Arc, Barrier};
use uuid::Uuid;
use super::support::*;

/// The gate. Open with estate ID A, write, close; open the same database with
/// a newly minted estate ID B and read the row back. The tables are in the
/// fixed estate schema and no `pk_` schema was made.
// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn postgres_reopen_with_new_estate_id_reads_back_what_was_written() {
    let Some(db) = TestDatabase::from_env("postgres_reopen_with_new_estate_id_reads_back_what_was_written")
    else {
        return;
    };
    let written = item("alpha", "written through estate A");

    let a = open(&db, Uuid::new_v4());
    a.row_store().insert("reopen_items", written.clone()).expect("insert through A");
    a.close().expect("close A");

    let b = open(&db, Uuid::new_v4());
    let rows = b.row_store().query("reopen_items", None, &[], None, None).expect("read through B");
    assert_eq!(rows.len(), 1, "the row written through estate A must read back through estate B");
    for (column, value) in &written {
        assert_eq!(rows[0].values.get(column), Some(value), "column {column}");
    }
    b.close().expect("close B");

    let mut client = postgres::Client::connect(&db, postgres::NoTls).expect("raw client");
    assert_eq!(schemas_holding(&mut client, "reopen_items"), vec![EXPECTED_SCHEMA.to_string()]);
    assert_eq!(schemas_holding(&mut client, "_storagekit_meta"), vec![EXPECTED_SCHEMA.to_string()]);
    assert_eq!(pk_schema_count(&mut client), 0, "no per-estate pk_ schema may be created");
}

/// Concurrent opens of one fresh database: every storage opens, and the
/// database ends with exactly one estate schema that all of them share.
// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn postgres_concurrent_opens_share_one_estate_schema() {
    let Some(db) = TestDatabase::from_env("postgres_concurrent_opens_share_one_estate_schema") else {
        return;
    };
    const OPENERS: usize = 8;
    let url = Arc::new(db.url().to_string());
    let barrier = Arc::new(Barrier::new(OPENERS));
    let handles: Vec<_> = (0..OPENERS)
        .map(|i| {
            let url = url.clone();
            let barrier = barrier.clone();
            std::thread::spawn(move || {
                let storage = PostgresStorage::new(EstateConfiguration::new(
                    Uuid::new_v4(),
                    BackendConfiguration::Postgresql {
                        connection_string: url.to_string(),
                        pool_size: 1,
                        connection_timeout_secs: 5.0,
                        idle_timeout_secs: 30.0,
                    },
                ))
                .expect("construct postgres storage");
                barrier.wait();
                let opened = storage.open(&schema());
                if opened.is_ok() {
                    // Each opener writes its own row; all must land in the one schema.
                    storage
                        .row_store()
                        .insert("reopen_items", item(&format!("opener-{i}"), "concurrent"))
                        .map(|_| ())
                        .and_then(|_| storage.close())
                } else {
                    opened
                }
            })
        })
        .collect();
    for (i, handle) in handles.into_iter().enumerate() {
        let result = handle.join().expect("opener thread panicked");
        assert!(result.is_ok(), "concurrent opener {i} failed: {result:?}");
    }

    let mut client = postgres::Client::connect(&db, postgres::NoTls).expect("raw client");
    let estate_schemas: i64 = client
        .query_one("SELECT count(*) FROM pg_namespace WHERE nspname = $1", &[&EXPECTED_SCHEMA])
        .expect("pg_namespace")
        .get(0);
    assert_eq!(estate_schemas, 1, "exactly one estate schema");
    assert_eq!(schemas_holding(&mut client, "reopen_items"), vec![EXPECTED_SCHEMA.to_string()]);
    let rows: i64 = client
        .query_one(&format!("SELECT count(*) FROM \"{EXPECTED_SCHEMA}\".\"reopen_items\""), &[])
        .expect("count rows")
        .get(0);
    assert_eq!(rows, OPENERS as i64, "every opener's row is in the one schema");
    assert_eq!(pk_schema_count(&mut client), 0, "no per-estate pk_ schema may be created");
}
