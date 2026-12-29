#![cfg(feature = "test-support")]

use crate::bulk_write_unwind_support::scratch_path;
use crate::replaced_file_close_support::{active_storage, read_only, report_outcomes, rows, Outcome, Replacement};
use persistence_kit::{sqlite_open_v2, BackendConfiguration, EstateConfiguration, SqliteStorage, Storage, TypedValue};
use rusqlite::{config::DbConfig, OpenFlags};
use std::{fs, path::Path};
use uuid::Uuid;

#[test]
fn replaced_file_close() {
    report_outcomes(&[
        ("rename_over b_held a_with_data close_then_drop", (false, true, true, true)),
        ("rename_over b_held a_with_data drop_only", (false, true, true, false)),
        ("rename_over b_held a_minimal close_then_drop", (false, true, false, true)),
        ("rename_over b_held a_minimal drop_only", (false, true, false, false)),
        ("rename_over b_closed a_with_data close_then_drop", (false, false, true, true)),
        ("rename_over b_closed a_with_data drop_only", (false, false, true, false)),
        ("rename_over b_closed a_minimal close_then_drop", (false, false, false, true)),
        ("rename_over b_closed a_minimal drop_only", (false, false, false, false)),
        ("delete_and_recreate b_held a_with_data close_then_drop", (true, true, true, true)),
        ("delete_and_recreate b_held a_with_data drop_only", (true, true, true, false)),
        ("delete_and_recreate b_held a_minimal close_then_drop", (true, true, false, true)),
        ("delete_and_recreate b_held a_minimal drop_only", (true, true, false, false)),
        ("delete_and_recreate b_closed a_with_data close_then_drop", (true, false, true, true)),
        ("delete_and_recreate b_closed a_with_data drop_only", (true, false, true, false)),
        ("delete_and_recreate b_closed a_minimal close_then_drop", (true, false, false, true)),
        ("delete_and_recreate b_closed a_minimal drop_only", (true, false, false, false)),
    ], |name, (delete, held, data, close)| {
        let path = scratch_path();
        let p = path.as_str();
        let storage = active_storage(p, data);
        let reader = read_only(p);
        let pages: i64 = reader.query_row("PRAGMA page_count", [], |r| r.get(0)).unwrap();
        assert!(pages > 0, "{name}: A page_count={pages}");
        if data {
            assert_eq!(rows(&reader, "SELECT row_id FROM bulk ORDER BY row_id"), ["a-one", "a-two"], "{name}: A committed rows");
        }
        drop(reader);
        assert!(Path::new(p).exists(), "{name}: A main file");
        assert!(Path::new(&format!("{p}-wal")).exists(), "{name}: A WAL");
        let replacement = Replacement::build(p, &path.scratch().file("replacement.sqlite"), name);
        let outcome = replacement.replace(delete, name);
        if !matches!(outcome, Outcome::Green) {
            if data && matches!(outcome, Outcome::Refused) {
                assert_eq!(storage.row_store().count("bulk", None).unwrap(), 2, "{name}: A rows after refusal");
            }
            if close { Storage::close(&storage).unwrap(); }
            drop(storage);
            replacement.verify_partial(&outcome, name);
            return outcome;
        }
        let (holder, wal_len) = replacement.hold(held, name);
        if close { Storage::close(&storage).unwrap(); }
        drop(storage);
        replacement.verify(holder, wal_len, name);
        Outcome::Green
    });
}

#[test]
fn replaced_after_close() {
    report_outcomes(&[
        ("rename_over b_wal", (false, false)),
        ("rename_over b_checkpointed", (false, true)),
        ("delete_and_recreate b_wal", (true, false)),
        ("delete_and_recreate b_checkpointed", (true, true)),
    ], |name, (delete, checkpointed)| {
        let path = scratch_path();
        let p = path.as_str();
        let a = active_storage(p, true);
        Storage::close(&a).unwrap();
        drop(a);
        let q = path.scratch().file("replacement.sqlite");
        let replacement = Replacement::build(p, &q, name);
        if checkpointed {
            let conn = sqlite_open_v2(&q, OpenFlags::default()).unwrap().unwrap();
            conn.set_db_config(DbConfig::SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE, true).unwrap();
            let (busy, _, _): (i64, i64, i64) = conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).unwrap();
            assert_eq!(busy, 0, "{name}: B checkpoint");
            conn.close().unwrap();
        }
        let copy = path.scratch().file("main-copy.sqlite");
        fs::copy(&q, &copy).unwrap();
        let main = read_only(&copy);
        let table_count: i64 = main.query_row("SELECT count(*) FROM sqlite_schema WHERE name='b_rows'", [], |r| r.get(0)).unwrap();
        assert_eq!(table_count, if checkpointed { 1 } else { 0 }, "{name}: B main-file table");
        if checkpointed {
            assert_eq!(rows(&main, "SELECT id FROM b_rows ORDER BY id"), ["b-one", "b-three", "b-two"], "{name}: B main-file rows");
        }
        drop(main);
        assert!(matches!(replacement.replace(delete, name), Outcome::Green), "{name}: replacement refused or partial");
        let reopened = SqliteStorage::admit(EstateConfiguration::new(
            Uuid::new_v4(), BackendConfiguration::Sqlite { path: p.into(), busy_timeout_secs: 5.0 },
        )).unwrap().unwrap();
        reopened.activate().unwrap();
        let mut ids: Vec<String> = reopened.row_store().query("b_rows", None, &[], None, None).unwrap().into_iter().map(|row| {
            match row.get("id").unwrap() { TypedValue::Text(id) => id.clone(), other => panic!("{name}: unexpected id {other:?}") }
        }).collect();
        ids.sort();
        assert_eq!(ids, ["b-one", "b-three", "b-two"], "{name}: reopened B rows");
        assert!(!reopened.table_exists("bulk").unwrap(), "{name}: A table absent");
        let raw = read_only(p);
        let integrity: String = raw.query_row("PRAGMA integrity_check", [], |r| r.get(0)).unwrap();
        assert_eq!(integrity, "ok", "{name}: B integrity");
        drop(raw);
        Storage::close(&reopened).unwrap();
        drop(reopened);
        Outcome::Green
    });
}
