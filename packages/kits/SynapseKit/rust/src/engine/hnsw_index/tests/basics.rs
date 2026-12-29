// codechi:test zut
//! Insert and search, tombstone and compact, clear, and dimension mismatches.

use super::*;

// MARK: - Basic insert + search

#[test]
fn empty_index_returns_empty() {
    let idx = make_index();
    let result = idx.search(&[1.0, 0.0, 0.0], "m", 5).unwrap();
    assert!(result.is_empty());
}

#[test]
fn single_insert_then_search() {
    let mut idx = make_index();
    idx.insert("a".into(), "m".into(), v3(1.0, 0.0, 0.0));
    let results = idx.search(&[1.0, 0.0, 0.0], "m", 1).unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].item_id, "a");
}

#[test]
fn identical_vector_distance_near_zero() {
    let mut idx = make_index();
    let v = v3(0.6, 0.8, 0.0);
    idx.insert("a".into(), "m".into(), v.clone());
    let results = idx.search(&v, "m", 1).unwrap();
    assert_eq!(results.len(), 1);
    let dist_f = results[0].distance as f32 / 10_000.0;
    assert!(dist_f.abs() < 1e-2, "expected ~0 cosine distance, got {}", dist_f);
}

#[test]
fn model_id_filter() {
    let mut idx = make_index();
    idx.insert("a".into(), "model-a".into(), v3(1.0, 0.0, 0.0));
    idx.insert("b".into(), "model-b".into(), v3(1.0, 0.0, 0.0));
    let results = idx.search(&[1.0, 0.0, 0.0], "model-a", 5).unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].item_id, "a");
}

#[test]
fn upsert_replaces_old_node() {
    let mut idx = make_index();
    idx.insert("a".into(), "m".into(), v3(1.0, 0.0, 0.0));
    idx.insert("a".into(), "m".into(), v3(0.0, 1.0, 0.0));
    // After upsert, there is one live node (the new one).
    assert_eq!(idx.live_count(), 1);
}

// MARK: - Tombstone + compact

#[test]
fn tombstone_excludes_from_search() {
    let mut idx = make_index();
    idx.insert("a".into(), "m".into(), v3(1.0, 0.0, 0.0));
    idx.insert("b".into(), "m".into(), v3(0.0, 1.0, 0.0));
    idx.tombstone("a");
    let results = idx.search(&[1.0, 0.0, 0.0], "m", 5).unwrap();
    assert!(results.iter().all(|r| r.item_id != "a"),
        "tombstoned node 'a' must not appear in search results");
}

#[test]
fn compact_removes_tombstones() {
    let mut idx = make_index();
    idx.insert("a".into(), "m".into(), v3(1.0, 0.0, 0.0));
    idx.insert("b".into(), "m".into(), v3(0.0, 1.0, 0.0));
    idx.tombstone("a");
    idx.compact();
    assert_eq!(idx.live_count(), 1);
    // 'b' is still searchable after compact.
    let results = idx.search(&[0.0, 1.0, 0.0], "m", 1).unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].item_id, "b");
}

// MARK: - Clear

#[test]
fn clear_empties_index() {
    let mut idx = make_index();
    idx.insert("a".into(), "m".into(), v3(1.0, 0.0, 0.0));
    idx.clear();
    assert_eq!(idx.total_count(), 0);
    let results = idx.search(&[1.0, 0.0, 0.0], "m", 5).unwrap();
    assert!(results.is_empty());
}

// MARK: - Dim mismatch

#[test]
fn insert_dim_mismatch_is_noop() {
    let mut idx = make_index();
    idx.insert("a".into(), "m".into(), v3(1.0, 0.0, 0.0)); // stride=12
    idx.insert("b".into(), "m".into(), vec![1.0, 0.0]);     // stride=8 → mismatch
    // 'b' must not appear; only 'a' is in the index.
    assert_eq!(idx.live_count(), 1);
}

#[test]
fn search_dim_mismatch_returns_error() {
    let mut idx = make_index();
    idx.insert("a".into(), "m".into(), v3(1.0, 0.0, 0.0)); // dim=3
    let err = idx.search(&[1.0, 0.0], "m", 1);             // dim=2 → mismatch
    assert!(err.is_err());
}
