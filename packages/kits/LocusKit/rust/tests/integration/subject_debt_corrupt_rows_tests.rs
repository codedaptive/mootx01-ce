// codechi:test zit
use std::collections::BTreeMap;

use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use rusqlite::{params, types::Value, OpenFlags};

use crate::scratch::ScratchDir;
use crate::subject_debt_corrupt_rows_fixture::{make_id, sample_drawer, NOW};

#[test]
fn subject_debt_batch_flags_drawer_decode_failure() {
    check_corrupt_row("lineageID", "not-a-uuid");
}

#[test]
fn subject_debt_batch_flags_storage_decode_failure() {
    check_corrupt_row("filedAt", "not-a-date");
}

fn check_corrupt_row(column: &str, bad: &str) {
        let scratch = ScratchDir::new("subject-debt-corrupt");
        let path = scratch.file("estate.sqlite");
        let store = SqliteDrawerStore::from_path(&path, NOW, None, 5.0).unwrap();
        let bad_id = make_id();
        let mut bad_drawer = sample_drawer(&bad_id);
        bad_drawer.event_time = NOW - 100;
        store.add_drawer(&bad_drawer, NOW).unwrap();
        let mut good_ids = Vec::new();
        for offset in 0..3 {
            let id = make_id();
            let mut drawer = sample_drawer(&id);
            drawer.event_time = NOW + offset;
            store.add_drawer(&drawer, NOW).unwrap();
            good_ids.push(id);
        }
        let raw = persistence_kit::sqlite_open_v2(&path, OpenFlags::default()).unwrap().unwrap();
        raw.execute(&format!("UPDATE drawers SET \"{column}\" = ?1 WHERE id = ?2"), params![bad, bad_id]).unwrap();
        let snapshot = || {
            let mut statement = raw.prepare("SELECT * FROM drawers WHERE id = ?1").unwrap();
            let names: Vec<String> = statement.column_names().into_iter().map(str::to_string).collect();
            statement.query_row([&bad_id], |row| {
                names.iter().enumerate().map(|(i, name)| Ok((name.clone(), row.get::<_, Value>(i)?))).collect::<rusqlite::Result<BTreeMap<_, _>>>()
            }).unwrap()
        };
        let mut before = snapshot();
        let Value::Integer(bits) = before.remove("operationalBitmap").unwrap() else { panic!("bitmap is not integer") };
        let batch = store.subject_debt_batch_for_producer(2, &[], None).unwrap();
        assert_eq!(batch.iter().map(|d| d.id.clone()).collect::<Vec<_>>(), good_ids[..2], "{column}");
        let mut after = snapshot();
        assert_eq!(after.remove("operationalBitmap"), Some(Value::Integer(bits | (1i64 << 32))), "{column}");
        assert_eq!(after, before, "{column}: non-bitmap columns");
        assert_eq!(store.count_subject_debt_for_producer(&[], None).unwrap(), 3, "{column}");
        let again = store.subject_debt_batch_for_producer(3, &[], None).unwrap();
        assert_eq!(again.iter().map(|d| d.id.clone()).collect::<Vec<_>>(), good_ids, "{column}");
        assert_eq!(snapshot().get("operationalBitmap"), Some(&Value::Integer(bits | (1i64 << 32))));
}
