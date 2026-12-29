// codechi:test zit
//! The wrapping row stores forward the projected read and never cache a projected result.

use super::projected_support::{assert_id_only_rows, UnselectedCellStore};
use super::support::enabled_cache;
use crate::caching_row_store::CachingRowStore;
use crate::hashing_row_store::{HashOnWriteConfig, HashingRowStore};
use crate::predicate::StoragePredicate;
use crate::row_store::RowStore;
use crate::types::{Column, TypedValue};
use std::collections::HashSet;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use uuid::Uuid;

#[test]
fn caching_row_store_forwards_the_projected_read() {
    let (readable, unreadable) = (Uuid::new_v4(), Uuid::new_v4());
    let backing = Arc::new(UnselectedCellStore::new(readable, unreadable));
    let cached = CachingRowStore::new(backing.clone(), enabled_cache());
    let rows = cached.query_projected("things", &["id"], None, &[], None, None).expect("projected read");
    assert_id_only_rows(&rows, &[readable, unreadable], "caching projected");
    assert_eq!(
        backing.projected_reads.load(Ordering::SeqCst),
        1,
        "the projection is forwarded to the backing store's projected read"
    );
    assert!(
        cached.query_projected("things", &["id", "name"], None, &[], None, None).is_err(),
        "a projection that names the unreadable cell raises through the wrapper"
    );
}

#[test]
fn hashing_row_store_forwards_the_projected_read() {
    let (readable, unreadable) = (Uuid::new_v4(), Uuid::new_v4());
    let backing = Arc::new(UnselectedCellStore::new(readable, unreadable));
    let config = HashOnWriteConfig {
        hashable_tables: HashSet::new(),
        hash_provider: Box::new(|_, _, _| panic!("this test writes nothing")),
        parent_chain_provider: Box::new(|_, _| None),
    };
    let hashing = HashingRowStore::new(backing.clone(), config, None);
    let rows = hashing.query_projected("things", &["id"], None, &[], None, None).expect("projected read");
    assert_id_only_rows(&rows, &[readable, unreadable], "hashing projected");
    assert_eq!(
        backing.projected_reads.load(Ordering::SeqCst),
        1,
        "the projection is forwarded to the backing store's projected read"
    );
    assert!(
        hashing.query_projected("things", &["id", "name"], None, &[], None, None).is_err(),
        "a projection that names the unreadable cell raises through the wrapper"
    );
}

#[test]
fn caching_row_store_never_caches_a_projected_result() {
    let (readable, unreadable) = (Uuid::new_v4(), Uuid::new_v4());
    let backing = Arc::new(UnselectedCellStore::new(readable, unreadable));
    let cached = CachingRowStore::new(backing.clone(), enabled_cache());
    let by_key = StoragePredicate::Eq(Column::new("things", "id"), TypedValue::Uuid(readable));
    let narrowed = cached
        .query_projected("things", &["id"], Some(&by_key), &[], None, None)
        .expect("projected key read");
    assert_id_only_rows(&narrowed, &[readable], "caching projected key read");
    // A narrowed row admitted to the cache would answer this read without `name`.
    let full = cached.query("things", Some(&by_key), &[], None, None).expect("unprojected key read");
    assert_eq!(full.len(), 1, "the unprojected key read returns the one row");
    assert_eq!(
        full[0].get("name"),
        Some(&TypedValue::Text("ok".to_string())),
        "the unprojected key read returns the full row, not the narrowed one"
    );
    assert_eq!(
        backing.projected_reads.load(Ordering::SeqCst),
        1,
        "the projection is forwarded to the backing store's projected read"
    );
}
