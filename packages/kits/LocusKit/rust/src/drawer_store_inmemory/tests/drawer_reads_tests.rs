// codechi:test zit
//! Drawer reads: by wing, by wing and room, by source, by parent node, and every drawer id.
use super::*;

#[test]
fn drawers_in_wing_excludes_tombstoned_in_event_time_order() {
    // Event time defaults to filed_at (`Drawer::new`), so the filed_at
    // spread below is the event-time order the room read uses.
    let store = open_store();
    let mut d1 = sample_drawer_with_nodes(&store, "d1", "w", "k", "first");
    d1.filed_at = NOW + 10;
    let mut d2 = sample_drawer_with_nodes(&store, "d2", "w", "k", "second");
    d2.filed_at = NOW + 20;
    // Same parent_node_id as d1/d2 (same wing+room nodes already exist).
    d2.parent_node_id = d1.parent_node_id.clone();
    let mut d3 = sample_drawer_with_nodes(&store, "d3", "w", "k", "tombstoned");
    d3.filed_at = NOW + 30;
    d3.tombstoned_at = Some(NOW + 31);
    d3.parent_node_id = d1.parent_node_id.clone();
    store.add_drawer(&d1, NOW).unwrap();
    store.add_drawer(&d2, NOW).unwrap();
    store.add_drawer(&d3, NOW).unwrap();
    let rows = store.drawers_in_wing("w").unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].id, tid("d1"));
    assert_eq!(rows[1].id, tid("d2"));
}

/// One parent named in both UUID spellings, with enough other parents
/// between them that an exact-string dedup would put the two spellings
/// in different statements: the parent's drawers come back once. The
/// fillers ("Z-…") sort after uppercase hex and before lowercase, so the
/// uppercase spelling lands in the first half-chunk and the lowercase one
/// in the last; `id_key` folds them into one parent before chunking.
#[test]
fn parented_rows_fold_both_spellings_of_one_parent_across_chunks() {
    let store = open_store();
    let d1 = sample_drawer_with_nodes(&store, "d1", "w", "k", "only");
    store.add_drawer(&d1, NOW).unwrap();
    let parent = d1.parent_node_id.clone();
    let per_statement = persistence_kit::IN_LIST_CHUNK_SIZE / 2;
    let mut parents = vec![parent.to_uppercase()];
    parents.extend((0..per_statement * 2).map(|i| format!("Z-{i:05}")));
    parents.push(parent.to_lowercase());
    let rows = store.inner.live_drawer_rows_parented_by(&parents).unwrap();
    assert_eq!(rows.len(), 1, "the parent's one drawer, returned once");
}

#[test]
fn drawers_in_wing_room_filters_on_both() {
    let store = open_store();
    let d1 = sample_drawer_with_nodes(&store, "d1", "w", "k", "kitchen-row");
    let d2 = sample_drawer_with_nodes(&store, "d2", "w", "study", "study-row");
    store.add_drawer(&d1, NOW).unwrap();
    store.add_drawer(&d2, NOW).unwrap();
    let kitchen = store.drawers_in_wing_room("w", "k").unwrap();
    assert_eq!(kitchen.len(), 1);
    assert_eq!(kitchen[0].id, tid("d1"));
}

#[test]
fn drawers_by_source_orders_by_chunk_index() {
    let store = open_store();
    let mut d1 = sample_drawer("d1", "w", "k", "chunk-2");
    d1.source_file = Some("file.txt".to_string());
    d1.chunk_index = Some(2);
    d1.filed_at = NOW + 5;
    let mut d2 = sample_drawer("d2", "w", "k", "chunk-0");
    d2.source_file = Some("file.txt".to_string());
    d2.chunk_index = Some(0);
    d2.filed_at = NOW + 10;
    let mut d3 = sample_drawer("d3", "w", "k", "chunk-1");
    d3.source_file = Some("file.txt".to_string());
    d3.chunk_index = Some(1);
    d3.filed_at = NOW + 3;
    store.add_drawer(&d1, NOW).unwrap();
    store.add_drawer(&d2, NOW).unwrap();
    store.add_drawer(&d3, NOW).unwrap();
    let rows = store.drawers_by_source("file.txt").unwrap();
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0].id, tid("d2"));
    assert_eq!(rows[1].id, tid("d3"));
    assert_eq!(rows[2].id, tid("d1"));
}

#[test]
fn drawer_ids_returns_every_drawer_id() {
    let store = open_store();
    store
        .add_drawer(&sample_drawer("a", "w", "k", "one"), NOW)
        .unwrap();
    store
        .add_drawer(&sample_drawer("b", "w", "k", "two"), NOW)
        .unwrap();
    let mut ids = store.drawer_ids().unwrap();
    ids.sort();
    let mut want = vec![tid("a"), tid("b")];
    want.sort();
    assert_eq!(ids, want);
}
