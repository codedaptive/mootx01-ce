// codechi:test zit
//! `SqliteDrawerStore` forwards the tunnel reads to its core, never to the fail-loud trait default.

use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::tunnel::Tunnel;

use super::support::{NOW, TempDb, open_sqlite, tid};

// ---------------------------------------------------------------------------
// Durable-newtype trait-default regression guard
//
// `SqliteDrawerStore` is a newtype over `DrawerStoreCore` that hand-forwards
// every method to `.0` with no `Deref`. A method that is not forwarded inherits
// the fail-loud trait default and hard-errors on a real estate. These tests
// assert that `all_tunnels` (and the B-1 reader path that depends on it) return
// the real DrawerStoreCore result on the durable SQLite backend, never
// DatabaseUnavailable.
// ---------------------------------------------------------------------------

/// `active_tunnels_from_sources` on the durable SQLite newtype forwards to
/// the core read (never the fail-loud default) and reads an anchor list
/// longer than SQLite's expression depth (1,000) in chunks, since one OR
/// chain over that many anchors fails with "Expression tree is too large".
#[test]
fn active_tunnels_from_sources_durable_sqlite_reads_a_long_anchor_list_in_chunks() {
    let db = TempDb::new();
    let store = open_sqlite(db.path());
    for i in 0..3 {
        let mut t = Tunnel::new(
            format!("t{i}"), "w1".to_string(), "k1".to_string(),
            "w1".to_string(), "p1".to_string(), "supplies".to_string(),
            "alice".to_string(), NOW + i,
        );
        t.source_drawer_id = Some(tid(&format!("src{i}")));
        t.target_drawer_id = Some(tid(&format!("dst{i}")));
        store.add_tunnel(&t).unwrap();
    }
    // 1,500 anchors, the three real sources scattered among them.
    let mut anchors: Vec<String> = (0..1500).map(|i| tid(&format!("anchor{i}"))).collect();
    anchors[7] = tid("src2");
    anchors[700] = tid("src0");
    anchors[1400] = tid("src1");
    let read = store.active_tunnels_from_sources(&anchors).unwrap();
    let mut ids: Vec<&str> = read.iter().map(|t| t.id.as_str()).collect();
    ids.sort();
    assert_eq!(ids, vec!["t0", "t1", "t2"], "every real source's tunnel, none invented");
    assert!(store.active_tunnels_from_sources(&[]).unwrap().is_empty());
}

/// `all_tunnels` on the durable SQLite newtype returns the real rows — it
/// must NOT inherit the fail-loud trait default. Populated case.
#[test]
fn all_tunnels_durable_sqlite_returns_real_rows() {
    let db = TempDb::new();
    let store = open_sqlite(db.path());

    // Two distinct tunnels in different wings so we exercise the
    // cross-wing aggregation `all_tunnels` performs.
    let mut t1 = Tunnel::new(
        "t1".to_string(),
        "w1".to_string(),
        "k1".to_string(),
        "w1".to_string(),
        "p1".to_string(),
        "supplies".to_string(),
        "alice".to_string(),
        NOW,
    );
    t1.source_drawer_id = Some(tid("d1"));
    let mut t2 = Tunnel::new(
        "t2".to_string(),
        "w2".to_string(),
        "k2".to_string(),
        "w2".to_string(),
        "p2".to_string(),
        "supplies".to_string(),
        "alice".to_string(),
        NOW,
    );
    t2.source_drawer_id = Some(tid("d2"));
    store.add_tunnel(&t1).unwrap();
    store.add_tunnel(&t2).unwrap();

    // The load-bearing assertion: this is `.unwrap()`, so a
    // DatabaseUnavailable from an inherited fail-loud default would panic.
    let all = store
        .all_tunnels()
        .expect("durable SQLite all_tunnels must return real rows, not DatabaseUnavailable");
    assert_eq!(all.len(), 2, "both tunnels across both wings must be returned");
}

/// `all_tunnels` on a genuinely empty durable SQLite estate returns an empty
/// Vec — NOT DatabaseUnavailable. Distinguishes "real empty result" from
/// "fail-loud trait default".
#[test]
fn all_tunnels_durable_sqlite_empty_estate_is_ok_empty() {
    let db = TempDb::new();
    let store = open_sqlite(db.path());
    let all = store
        .all_tunnels()
        .expect("empty durable estate must return Ok(empty), not DatabaseUnavailable");
    assert!(all.is_empty(), "fresh estate has no tunnels");
}

/// Guards the dreaming-reader B-1 path: `Estate::all_tunnels` (estate_verbs/tunnels.rs)
/// delegates to `DrawerStore::all_tunnels`. Over a SQLite-backed Estate this
/// must return real rows, not the hard error a fail-loud default would give.
#[test]
fn estate_all_tunnels_b1_path_works_on_sqlite_backend() {
    use locus_kit::estate::Estate;
    use locus_kit::estate_types::OwnerCredentials;
    use std::sync::Arc;

    let db = TempDb::new();
    let store = Arc::new(SqliteDrawerStore::from_path(db.path(), NOW, None, 5.0).unwrap());
    let estate = Estate::create(store.clone(), OwnerCredentials::new("owner"), None).unwrap();

    let mut t = Tunnel::new(
        "t1".to_string(),
        "w1".to_string(),
        "k1".to_string(),
        "w1".to_string(),
        "p1".to_string(),
        "supplies".to_string(),
        "alice".to_string(),
        NOW,
    );
    t.source_drawer_id = Some(tid("d1"));
    store.add_tunnel(&t).unwrap();

    let all = estate
        .all_tunnels()
        .expect("B-1 reader path must work on a SQLite-backed estate, not DatabaseUnavailable");
    assert_eq!(all.len(), 1, "the single estate tunnel must surface via the B-1 path");
}
