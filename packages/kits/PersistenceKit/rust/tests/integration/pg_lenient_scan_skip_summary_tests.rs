// codechi:test zit
use crate::common::TestDatabase;
use crate::lenient_scan_skip_summary_support::{check_good, scan, schema};
use persistence_kit::{
    BackendConfiguration, EstateCacheConfig, EstateConfiguration, EstateEncryptionConfig,
    IsolationLevel, PostgresStorage, Storage, StorageError, TypedValue,
};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use uuid::Uuid;

fn run_case(projected: bool, case: &str) {
    let Some(db) = TestDatabase::from_env("pg_lenient_scan_skip_summary") else { return };
    let mut config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::Postgresql {
        connection_string: db.url().to_string(), pool_size: 1,
        connection_timeout_secs: 5.0, idle_timeout_secs: 30.0,
    });
    config.cache_config = EstateCacheConfig::disabled();
    config.encryption_config = EstateEncryptionConfig::row_encryption();
    let storage = PostgresStorage::new(config).unwrap();
    storage.open(&schema()).unwrap();
    let captured = Arc::new(Mutex::new(Vec::<String>::new()));
    let sink = Arc::clone(&captured);
    storage.set_skip_summary_sink(Some(Arc::new(move |line| sink.lock().unwrap().push(line.to_owned()))));
    let mut conn = postgres::Client::connect(db.url(), postgres::NoTls).unwrap();
    conn.batch_execute("INSERT INTO moot.drawers (seq,id,filed_at,content) VALUES (0,'00000000-0000-0000-0000-000000000001','1970-01-01T00:00:00.000Z','good')").unwrap();
    if case == "multiple" {
        conn.batch_execute("INSERT INTO moot.drawers (seq,id,filed_at,content) VALUES
            (1,'00000000-0000-0000-0000-000000000002','infinity','x'),
            (2,'00000000-0000-0000-0000-000000000003','infinity','x'),
            (3,'00000000-0000-0000-0000-000000000004','-infinity','x')").unwrap();
    } else if case == "failure" {
        conn.batch_execute("INSERT INTO moot.drawers (seq,id,filed_at,content) VALUES (1,'00000000-0000-0000-0000-000000000002','infinity','x')").unwrap();
        let values = BTreeMap::from([
            ("seq".into(), TypedValue::Int(2)),
            ("id".into(), TypedValue::Uuid(Uuid::parse_str("00000000-0000-0000-0000-000000000003").unwrap())),
            ("filed_at".into(), TypedValue::Timestamp(0)),
            ("content".into(), TypedValue::Text("sealed".into())),
        ]);
        storage.row_store().insert("drawers", values).unwrap();
        conn.batch_execute("UPDATE moot.drawers SET content = overlay(content placing CASE substring(content from 3 for 1) WHEN '0' THEN '1' ELSE '0' END from 3 for 1) WHERE seq = 2").unwrap();
    }
    for transaction in [false, true] {
        captured.lock().unwrap().clear();
        let check = |result: persistence_kit::StorageResult<(Vec<persistence_kit::StorageRow>, usize)>| {
            match case {
                "multiple" => {
                    let (rows, skipped) = result.unwrap();
                    check_good(&rows, skipped, 3);
                    assert_eq!(*captured.lock().unwrap(), vec!["lenient scan skipped 3 row(s) in table 'drawers': column 'filed_at': timestamp is outside 0001-9999; first out-of-range timestamp: postgres read failed: timestamp infinity is outside 0001-01-01T00:00:00.000Z to 9999-12-31T23:59:59.999Z"]);
                }
                "clean" => {
                    let (rows, skipped) = result.unwrap();
                    check_good(&rows, skipped, 0);
                    assert!(captured.lock().unwrap().is_empty());
                }
                "failure" => {
                    assert!(matches!(result, Err(StorageError::BackendError { .. })));
                    assert_eq!(*captured.lock().unwrap(), vec!["lenient scan skipped 1 row(s) in table 'drawers': column 'filed_at': timestamp is outside 0001-9999; first out-of-range timestamp: postgres read failed: timestamp infinity is outside 0001-01-01T00:00:00.000Z to 9999-12-31T23:59:59.999Z"]);
                }
                _ => unreachable!(),
            }
        };
        if transaction {
            storage.transaction(IsolationLevel::ReadCommitted, &mut |tx| {
                check(scan(tx.row_store().as_ref(), projected));
                Ok(())
            }).unwrap();
        } else {
            check(scan(storage.row_store().as_ref(), projected));
        }
    }
    storage.close().unwrap();
}

#[test]
fn query_skip_corrupt_emits_one_summary_per_postgres_scan() {
    for case in ["multiple", "clean", "failure"] { run_case(false, case); }
}

#[test]
fn query_projected_skip_corrupt_emits_one_summary_per_postgres_scan() {
    for case in ["multiple", "clean", "failure"] { run_case(true, case); }
}
