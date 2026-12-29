// codechi:test zit
//! recent_item_ids order, and keyword and recent reads after the column projection.

use super::*;

/// `recent_item_ids` returns distinct items newest-first — the probe
/// surface for bounded sweeps (contradiction hunter,
/// VectorSimilaritySignal), so a bounded window always contains the
/// latest captures. Multiple rows per item must not duplicate or
/// displace items.
#[test]
fn recent_item_ids_newest_first_distinct() {
    let store = fresh_store();
    let engram = Engram::new(9, 9, 9, 9);
    for (item, at) in [("old-item", FILED_AT_1), ("mid-item", FILED_AT_1 + 100), ("new-item", FILED_AT_1 + 200)] {
        for model in ["model-one", "model-two"] {
            store
                .add_vector(item, &engram, model, "1.0", at)
                .expect("add_vector");
        }
    }
    let recent = store.recent_item_ids(2).expect("recent_item_ids");
    assert_eq!(
        recent,
        vec!["new-item".to_string(), "mid-item".to_string()],
        "recent_item_ids must return distinct items newest-first"
    );
    let all = store.recent_item_ids(10).expect("recent_item_ids");
    assert_eq!(
        all,
        vec![
            "new-item".to_string(),
            "mid-item".to_string(),
            "old-item".to_string()
        ]
    );
}

/// `find_by_keyword` returns correct results with column projection.
///
/// Regression guard: the query projects only `item_id`, so payload blobs are not read.
/// This test verifies correct item-ID results still come back through `query_projected`,
/// confirming no dependency on payload being present.
#[test]
fn find_by_keyword_correct_after_column_projection() {
    let store = fresh_store();
    let engram = Engram::new(0xAAAA_BBBB_CCCC_DDDD, 0xEEEE_FFFF_0000_1111,
                             0x2222_3333_4444_5555, 0x6666_7777_8888_9999);
    for item in &["proj-alpha", "proj-bravo", "proj-charlie"] {
        for model in &["model-a", "model-b"] {
            store.add_vector(item, &engram, model, "1.0", FILED_AT_1).expect("add_vector");
        }
    }
    let hits = store.find_by_keyword("proj", 3).expect("find_by_keyword");
    assert_eq!(hits.len(), 3, "limit 3 must return all three projected items");
    let hit_set: std::collections::HashSet<_> = hits.iter().map(|s| s.as_str()).collect();
    assert!(hit_set.contains("proj-alpha"));
    assert!(hit_set.contains("proj-bravo"));
    assert!(hit_set.contains("proj-charlie"));
}

/// `recent_item_ids` returns correct results with column projection.
///
/// Regression guard: the column projection `["item_id", "filed_at"]` must
/// not break distinct-item dedup or newest-first ordering. Projected rows
/// carry only item_id and filed_at — this confirms the function works
/// correctly without payload, model_id, or other columns present.
#[test]
fn recent_item_ids_correct_after_column_projection() {
    let store = fresh_store();
    let engram = Engram::new(7, 7, 7, 7);
    // Three items at distinct filing times; two models each.
    for (item, ts) in &[("oldest", FILED_AT_1), ("middle", FILED_AT_2), ("newest", FILED_AT_3)] {
        for model in &["model-x", "model-y"] {
            store.add_vector(item, &engram, model, "1.0", *ts).expect("add_vector");
        }
    }
    let top2 = store.recent_item_ids(2).expect("recent_item_ids");
    assert_eq!(top2, vec!["newest", "middle"],
        "projection must not break newest-first ordering");
    let all3 = store.recent_item_ids(10).expect("recent_item_ids");
    assert_eq!(all3, vec!["newest", "middle", "oldest"],
        "projection must not break full enumeration");
}

/// `find_by_keyword` returns empty immediately when the query is empty.
///
/// Regression guard: an empty query must short-circuit before issuing any SQL,
/// not match every row via LIKE '%%'.
#[test]
fn find_by_keyword_empty_query_returns_empty() {
    let store = fresh_store();
    let engram = Engram::new(1, 2, 3, 4);
    // Insert a row so the table is non-empty; a LIKE '%%' scan would match it.
    store.add_vector("some-item", &engram, "test-model", "1.0", FILED_AT_1)
         .expect("add_vector");
    let result = store.find_by_keyword("", 100).expect("find_by_keyword");
    assert!(result.is_empty(), "empty query must return empty without scanning");
}
