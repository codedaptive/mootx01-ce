// codechi:test zit
//! CachingRowStore tests: LRU eviction and the invalidation generation.

use super::support::{make_storage, id_predicate, row};
use crate::cache_config::EstateCacheConfig;
use crate::caching_row_store::CachingRowStore;
use crate::row_store::RowStore;
use crate::storage::Storage;
use crate::types::TypedValue;
use std::sync::Arc;

// ─────────────────────────────────────────────────────────────────
// LRU eviction
// ─────────────────────────────────────────────────────────────────

#[test]
fn lru_eviction_fires_on_ceiling_exceeded() {
    let storage = make_storage();
    let backing = storage.row_store();

    // Row estimate: 64 overhead + "id"(2)+8 + UUID(24) + "name"(4)+8 + "alice"(5)+16 = 131
    // Ceiling = 200 → first row admitted, second evicts first.
    let caching = Arc::new(CachingRowStore::new(
        backing.clone(),
        EstateCacheConfig::new(true, 200, 2),
    ));

    let id_a = uuid::Uuid::new_v4();
    let id_b = uuid::Uuid::new_v4();
    let pred_a = id_predicate(id_a);
    let pred_b = id_predicate(id_b);

    backing.insert("things", row(id_a, "alice")).unwrap();
    backing.insert("things", row(id_b, "bob")).unwrap();

    // Populate A (LRU = A)
    caching.query("things", Some(&pred_a), &[], None, None).unwrap();
    // Populate B → ceiling exceeded → A evicted, B cached
    caching.query("things", Some(&pred_b), &[], None, None).unwrap();

    // Delete both from backing to distinguish cache hit from backing hit
    backing.delete("things", &pred_a).unwrap();
    backing.delete("things", &pred_b).unwrap();

    // B: still in cache → hit
    let result_b = caching
        .query("things", Some(&pred_b), &[], None, None)
        .unwrap();
    assert_eq!(result_b.len(), 1, "B was admitted last; still in cache");

    // A: evicted → miss → backing has nothing → empty
    let result_a = caching
        .query("things", Some(&pred_a), &[], None, None)
        .unwrap();
    assert_eq!(result_a.len(), 0, "A was evicted by LRU; backing returns nothing");
}

#[test]
fn evicted_row_falls_through_to_backing() {
    let storage = make_storage();
    let backing = storage.row_store();
    let caching = Arc::new(CachingRowStore::new(
        backing.clone(),
        EstateCacheConfig::new(true, 200, 2),
    ));

    let id_a = uuid::Uuid::new_v4();
    let id_b = uuid::Uuid::new_v4();
    let pred_a = id_predicate(id_a);
    let pred_b = id_predicate(id_b);

    backing.insert("things", row(id_a, "first")).unwrap();
    backing.insert("things", row(id_b, "second")).unwrap();

    // Populate A, then B. A gets evicted. Backing still has both rows.
    caching.query("things", Some(&pred_a), &[], None, None).unwrap();
    caching.query("things", Some(&pred_b), &[], None, None).unwrap();

    // A was evicted but the backing store still has it → fall through returns it
    let result_a = caching
        .query("things", Some(&pred_a), &[], None, None)
        .unwrap();
    assert_eq!(result_a.len(), 1, "evicted row still readable via backing store");
    assert_eq!(
        result_a[0].get("name"),
        Some(&TypedValue::Text("first".to_string()))
    );
}

/// F-6 (Swift twin: `lruEvictionDoesNotBumpGeneration`). SPEC B-13:
/// "generation counts invalidations only". Admitting a row that pushes an older
/// entry out of the hot tier must leave the generation unchanged: LRU eviction
/// is not an invalidation. Only a read that misses causes the eviction here.
/// It fails if `CacheState::evict_lru` bumps the generation.
#[test]
fn lru_eviction_does_not_bump_generation() {
    let storage = make_storage();
    let backing = storage.row_store();
    // Ceiling 200 holds one of these rows (about 131 bytes) at a time.
    let caching = Arc::new(CachingRowStore::new(
        backing.clone(),
        EstateCacheConfig::new(true, 200, 2),
    ));

    let id_a = uuid::Uuid::new_v4();
    let id_b = uuid::Uuid::new_v4();
    backing.insert("things", row(id_a, "alice")).unwrap();
    backing.insert("things", row(id_b, "bob")).unwrap();

    caching.query("things", Some(&id_predicate(id_a)), &[], None, None).unwrap();
    let generation_before = caching.generation();

    // Admitting B pushes A out of the hot tier.
    caching.query("things", Some(&id_predicate(id_b)), &[], None, None).unwrap();
    assert!(!caching.is_cached("things", id_a), "precondition: admitting B evicted A (LRU)");
    assert!(caching.is_cached("things", id_b), "precondition: B is admitted");

    assert_eq!(
        caching.generation(),
        generation_before,
        "LRU eviction is not an invalidation: the generation counts invalidations only (SPEC B-13)"
    );
}
