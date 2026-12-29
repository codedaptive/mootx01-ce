// codechi:test zit
use crate::common::ScratchDir;
use crate::lenient_scan_skip_summary_support::{check_good, scan, schema};
use persistence_kit::{
    BackendConfiguration, EstateCacheConfig, EstateConfiguration, EstateEncryptionConfig,
    SqliteStorage, Storage, StorageError,
};
use std::sync::{Arc, Mutex};
use uuid::Uuid;

fn run_case(projected: bool, case: &str) {
    let scratch = ScratchDir::new("sqlite_skip_summary");
    let path = scratch.file("estate.sqlite");
    let mut config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::Sqlite {
        path: path.clone(), busy_timeout_secs: 5.0,
    });
    config.cache_config = EstateCacheConfig::disabled();
    config.encryption_config = EstateEncryptionConfig::row_encryption();
    let key_id = config.encryption_config.key_identifier.clone().unwrap();
    let storage = SqliteStorage::new(config).unwrap();
    storage.open(&schema()).unwrap();
    let captured = Arc::new(Mutex::new(Vec::<String>::new()));
    let sink = Arc::clone(&captured);
    storage.set_skip_summary_sink(Some(Arc::new(move |line| sink.lock().unwrap().push(line.to_owned()))));
    let conn = persistence_kit::sqlite_open_v2(&path, rusqlite::OpenFlags::default()).unwrap().unwrap();
    conn.execute("INSERT INTO drawers (seq,id,filed_at,content) VALUES (0,'00000000-0000-0000-0000-000000000001','1970-01-01T00:00:00.000Z','good')", []).unwrap();
    if case == "multiple" {
        for (seq, id, timestamp) in [
            (1, "00000000-0000-0000-0000-000000000002", "garbage"),
            (2, "00000000-0000-0000-0000-000000000003", "+2026-06-12T18:02:48.000Z"),
            (3, "00000000-0000-0000-0000-000000000004", "+5 account 1234"),
            (4, "00000000-0000-0000-0000-000000000005", "+58432-12-25T03:04:25.000Z"),
            (5, "not-a-uuid", "1970-01-01T00:00:00.000Z"),
        ] {
            conn.execute("INSERT INTO drawers (seq,id,filed_at,content) VALUES (?1,?2,?3,'x')", rusqlite::params![seq, id, timestamp]).unwrap();
        }
    } else if case == "failure" {
        conn.execute("INSERT INTO drawers (seq,id,filed_at,content) VALUES (1,'00000000-0000-0000-0000-000000000002','garbage','x')", []).unwrap();
        conn.execute("INSERT INTO drawers (seq,id,filed_at,content,\"keyID\") VALUES (2,'00000000-0000-0000-0000-000000000003','1970-01-01T00:00:00.000Z',x'00',?1)", [&key_id]).unwrap();
    }
    let result = scan(storage.row_store().as_ref(), projected);
    match case {
        "multiple" => {
            let (rows, skipped) = result.unwrap();
            check_good(&rows, skipped, 5);
            assert_eq!(*captured.lock().unwrap(), vec!["lenient scan skipped 5 row(s) in table 'drawers': column 'filed_at': timestamp does not parse; column 'filed_at': timestamp is outside 0001-9999; column 'id': uuid does not parse; first out-of-range timestamp: +58432-12-25T03:04:25.000Z"]);
        }
        "clean" => {
            let (rows, skipped) = result.unwrap();
            check_good(&rows, skipped, 0);
            assert!(captured.lock().unwrap().is_empty());
        }
        "failure" => {
            assert!(matches!(result, Err(StorageError::BackendError { .. })));
            assert_eq!(*captured.lock().unwrap(), vec!["lenient scan skipped 1 row(s) in table 'drawers': column 'filed_at': timestamp does not parse"]);
        }
        _ => unreachable!(),
    }
    storage.close().unwrap();
}

#[test]
fn query_skip_corrupt_emits_one_summary_per_sqlite_scan() {
    for case in ["multiple", "clean", "failure"] { run_case(false, case); }
}

#[test]
fn query_projected_skip_corrupt_emits_one_summary_per_sqlite_scan() {
    for case in ["multiple", "clean", "failure"] { run_case(true, case); }
}
