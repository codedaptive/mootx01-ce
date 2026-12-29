// codechi:test zit
//! A read in flight across a write's eviction admits nothing (the generation guard).

use persistence_kit::caching_row_store::CachingRowStore;
use persistence_kit::RowStore;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use uuid::Uuid;

use super::racing_backing_support::RacingBacking;
use super::support::{cache_on, id_predicate, text_of};

/// R-14 generation guard (twin of the Swift `readAcrossWriteEvictionAdmitsNothing`).
/// A miss whose backing read is in flight when a write invalidates its key
/// admits nothing. The next read goes back to the backing and sees the write.
#[test]
fn read_across_write_eviction_admits_nothing() {
    let id = Uuid::new_v4();
    let backing = Arc::new(RacingBacking::new(id));
    let cache = Arc::new(CachingRowStore::new(backing.clone(), cache_on()));
    assert!(backing.cache.set(Arc::downgrade(&cache)).is_ok(), "cache handle registered once");
    backing.racing.store(true, Ordering::SeqCst);
    let pred = id_predicate(id);

    cache
        .query("items", Some(&pred), &[], None, None)
        .expect("racing read returns");
    assert_eq!(
        *backing.value.lock().unwrap(),
        "b",
        "precondition: the write landed and its invalidation ran during the read"
    );

    let after = cache
        .query("items", Some(&pred), &[], None, None)
        .expect("read after the write");
    assert_eq!(
        text_of(&after).as_deref(),
        Some("b"),
        "a read that raced an invalidation must not be admitted; the next read reaches the backing"
    );
}
