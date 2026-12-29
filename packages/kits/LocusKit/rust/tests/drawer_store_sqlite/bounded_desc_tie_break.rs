// codechi:test zit
//! The bounded DESC read breaks ties deterministically.

use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::DrawerStore;

use super::support::{NOW, TempDb, open_sqlite, tid};

// ---------------------------------------------------------------------------
// Bounded DESC deterministic tie-break tests
//
// These tests verify that the (eventTime DESC, content DESC, id DESC) compound
// sort key produces a stable total order on SQLite. A sort on the timestamp
// alone leaves tied rows in storage order; content and then id break the tie.
// id is the declared TEXT primary key, so the tie-break is the same on
// PostgreSQL (a SQLite rowid would not exist there).
// ---------------------------------------------------------------------------

/// Two consecutive `all_drawers_bounded_desc` calls over the same SQLite
/// estate must return identical ordering when drawers share the same eventTime
/// (and filed_at). Guards against tied rows coming back in a different order on
/// each read.
#[test]
fn all_drawers_bounded_desc_deterministic_on_tied_filed_at() {
    let db = TempDb::new();
    let store = open_sqlite(db.path());

    // Insert 5 drawers all with the same filed_at and eventTime (NOW) to
    // produce ties. Content, then the id (declared TEXT primary key), break
    // the tie: the same on every query and on PostgreSQL.
    let ids: Vec<String> = (0..5).map(|i| tid(&format!("tied-drawer-{}", i))).collect();
    let contents = ["ca", "cb", "cc", "cd", "ce"];
    for (id, content) in ids.iter().zip(contents.iter()) {
        let mut d = Drawer::new(id.as_str(), *content, &tid("node-w-r"), "alice", NOW, "test-v1");
        d.udc_code = "001".to_string();
        store.add_drawer(&d, NOW).unwrap();
    }

    // Two consecutive bounded DESC scans must return the same order.
    let first = store
        .all_drawers_bounded_desc(Some(10))
        .expect("first bounded_desc scan must succeed");
    let second = store
        .all_drawers_bounded_desc(Some(10))
        .expect("second bounded_desc scan must succeed");

    let first_ids: Vec<&str> = first.iter().map(|d| d.id.as_str()).collect();
    let second_ids: Vec<&str> = second.iter().map(|d| d.id.as_str()).collect();
    assert_eq!(
        first_ids, second_ids,
        "two consecutive bounded_desc scans over tied filed_at must return identical order;\
        first={:?} second={:?}",
        first_ids, second_ids
    );
    assert_eq!(first.len(), 5, "expected 5 rows, got {}", first.len());
}

/// `all_drawers_bounded_desc(limit)` must return exactly the reverse of
/// `all_drawers_bounded(limit)` when applied to the same fixed dataset.
/// This is the fundamental invariant of the (eventTime, content, id) compound key.
#[test]
fn all_drawers_bounded_desc_is_reverse_of_asc() {
    let db = TempDb::new();
    let store = open_sqlite(db.path());

    // Insert 5 drawers with strictly ordered filed_at values so the reversal
    // is unambiguous. Also guards the common case (no ties).
    let contents = ["d1", "d2", "d3", "d4", "d5"];
    for (i, content) in contents.iter().enumerate() {
        let id = tid(&format!("rev-drawer-{}", i));
        let mut d = Drawer::new(id.as_str(), *content, &tid("node-w-r"), "alice", NOW + i as i64, "test-v1");
        d.udc_code = "001".to_string();
        store.add_drawer(&d, NOW + i as i64).unwrap();
    }

    let asc = store
        .all_drawers_bounded(Some(10))
        .expect("all_drawers_bounded (ASC) must succeed");
    let desc = store
        .all_drawers_bounded_desc(Some(10))
        .expect("all_drawers_bounded_desc (DESC) must succeed");

    let asc_ids: Vec<&str> = asc.iter().map(|d| d.id.as_str()).collect();
    let desc_ids: Vec<&str> = desc.iter().map(|d| d.id.as_str()).collect();
    let asc_reversed: Vec<&str> = asc_ids.iter().copied().rev().collect();
    assert_eq!(
        desc_ids, asc_reversed,
        "all_drawers_bounded_desc must equal reverse(all_drawers_bounded);\
        asc={:?} desc={:?}",
        asc_ids, desc_ids
    );
}
