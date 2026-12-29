// codechi:test zit
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use rusqlite::OpenFlags;

use crate::scratch::ScratchDir;
use crate::subject_debt_corrupt_rows_fixture::{blob_id_row, make_id, sample_drawer, NOW};

#[test]
fn subject_debt_batch_fills_limit_past_unflaggable_row() {
    let scratch = ScratchDir::new("subject-debt-unflaggable");
    let path = scratch.file("estate.sqlite");
    let store = SqliteDrawerStore::from_path(&path, NOW, None, 5.0).unwrap();
    let stuck_id = make_id();
    let mut stuck = sample_drawer(&stuck_id);
    stuck.event_time = NOW - 100;
    store.add_drawer(&stuck, NOW).unwrap();
    let mut good_ids = Vec::new();
    for offset in 0..3 {
        let id = make_id();
        let mut drawer = sample_drawer(&id);
        drawer.event_time = NOW + offset;
        store.add_drawer(&drawer, NOW).unwrap();
        good_ids.push(id);
    }
    let raw = persistence_kit::sqlite_open_v2(&path, OpenFlags::default()).unwrap().unwrap();
    raw.execute("UPDATE drawers SET id = x'00', \"lineageID\" = '' WHERE id = ?1", [&stuck_id]).unwrap();
    let before = blob_id_row(&raw);
    for limit in 1..=3 {
        let batch = store.subject_debt_batch_for_producer(limit, &[], None).unwrap();
        assert_eq!(batch.iter().map(|d| d.id.clone()).collect::<Vec<_>>(), good_ids[..limit], "limit {limit}");
    }
    assert_eq!(blob_id_row(&raw), before);
    assert_eq!(store.count_subject_debt_for_producer(&[], None).unwrap(), 4);
}
