// codechi:test zit
//! The wrapping row stores forward the lenient scan, plain and projected, and never cache it.

use super::support::{assert_one_readable_one_skipped, enabled_cache, OneUnreadableRowStore};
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
fn caching_row_store_forwards_the_lenient_scan() {
    let id = Uuid::new_v4();
    let cached = CachingRowStore::new(Arc::new(OneUnreadableRowStore::new(id)), enabled_cache());
    let result = cached.query_skip_corrupt("things", None, &[], None, None).expect("scan");
    assert_one_readable_one_skipped(result, id, "caching");
}

#[test]
fn caching_row_store_never_caches_a_lenient_result() {
    let id = Uuid::new_v4();
    let backing = Arc::new(OneUnreadableRowStore::new(id));
    let cached = CachingRowStore::new(backing.clone(), enabled_cache());
    let by_key = StoragePredicate::Eq(Column::new("things", "id"), TypedValue::Uuid(id));
    cached.query_skip_corrupt("things", Some(&by_key), &[], None, None).expect("scan");
    // A strict read of the same key still goes to the backing store (and
    // raises there): the lenient result did not stand in for it.
    assert!(cached.query("things", Some(&by_key), &[], None, None).is_err());
    assert_eq!(backing.strict_reads.load(Ordering::SeqCst), 1);
}

#[test]
fn hashing_row_store_forwards_the_lenient_scan() {
    let id = Uuid::new_v4();
    let config = HashOnWriteConfig {
        hashable_tables: HashSet::new(),
        hash_provider: Box::new(|_, _, _| panic!("this test writes nothing")),
        parent_chain_provider: Box::new(|_, _| None),
    };
    let hashing = HashingRowStore::new(Arc::new(OneUnreadableRowStore::new(id)), config, None);
    let result = hashing.query_skip_corrupt("things", None, &[], None, None).expect("scan");
    assert_one_readable_one_skipped(result, id, "hashing");
}

#[test]
fn caching_row_store_forwards_the_projected_lenient_scan() {
    let id = Uuid::new_v4();
    let cached = CachingRowStore::new(Arc::new(OneUnreadableRowStore::new(id)), enabled_cache());
    let result = cached.query_projected_skip_corrupt("things", &["id"], None, &[], None, None).expect("scan");
    assert_one_readable_one_skipped(result, id, "caching projected");
}

#[test]
fn hashing_row_store_forwards_the_projected_lenient_scan() {
    let id = Uuid::new_v4();
    let config = HashOnWriteConfig {
        hashable_tables: HashSet::new(),
        hash_provider: Box::new(|_, _, _| panic!("this test writes nothing")),
        parent_chain_provider: Box::new(|_, _| None),
    };
    let hashing = HashingRowStore::new(Arc::new(OneUnreadableRowStore::new(id)), config, None);
    let result = hashing.query_projected_skip_corrupt("things", &["id"], None, &[], None, None).expect("scan");
    assert_one_readable_one_skipped(result, id, "hashing projected");
}
