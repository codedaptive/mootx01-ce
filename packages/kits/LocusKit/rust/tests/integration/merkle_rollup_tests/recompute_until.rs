// codechi:test zit
use std::cell::Cell;
use substrate_types::merkle_root::MerkleRoot;
use super::support::{NOW, TempDb, recompute_rows, recompute_walk, seeded_recompute_estate};

#[test]
fn recompute_until_stops_after_chest_without_writing_ancestors() {
    let db = TempDb::new();
    let (estate, ns, ids) = seeded_recompute_estate(&db);
    let (walk, all) = recompute_walk(&ns);
    estate.rollup_rooms_for_drawers(&ids).unwrap();
    let expected = recompute_rows(&ns, &all);
    for id in &all {
        ns.update_merkle_root(*id, &MerkleRoot::EMPTY, NOW + 10).unwrap();
    }
    let before = recompute_rows(&ns, &all);
    let root = ns.root_node().unwrap().unwrap();
    let wings = ns.child_nodes(root.id).unwrap();
    assert_eq!(wings.len(), 2);
    let room = ns.child_nodes(wings[1].id).unwrap().remove(0);
    let chests = ns.active_chests(room.id).unwrap();
    assert_eq!(chests.len(), 2);
    let n = walk.iter().position(|id| *id == chests[1].id).unwrap() + 1;
    assert_eq!(walk[n], room.id);
    let calls = Cell::new(0);
    let outcome = estate.recompute_all_merkle_roots_until(NOW + 1000, &|| {
        let count = calls.get();
        calls.set(count + 1);
        count < n
    }).unwrap();
    assert!(!outcome.completed);
    assert_eq!(outcome.finished_container_ids, walk[..n]);
    assert_eq!(calls.get(), n + 1);
    let after = recompute_rows(&ns, &all);
    for id in &all {
        if walk[..n].contains(id) {
            assert_eq!(after[id].merkle_root, expected[id].merkle_root);
            assert_ne!(after[id].merkle_root, before[id].merkle_root);
            assert_eq!(after[id].updated_at, NOW + 1000);
            assert_ne!(after[id].updated_at, before[id].updated_at);
            let mut expected_row = before[id].clone();
            expected_row.merkle_root = expected[id].merkle_root;
            expected_row.updated_at = NOW + 1000;
            assert_eq!(after[id], expected_row);
        } else {
            assert_eq!(after[id], before[id]);
        }
    }
}

#[test]
fn recompute_until_never_stop_matches_incremental_and_existing_verb() {
    let db = TempDb::new();
    let (estate, ns, ids) = seeded_recompute_estate(&db);
    let (walk, all) = recompute_walk(&ns);
    estate.rollup_rooms_for_drawers(&ids).unwrap();
    let expected = recompute_rows(&ns, &all);
    for id in &all {
        ns.update_merkle_root(*id, &MerkleRoot::EMPTY, NOW + 10).unwrap();
    }
    let outcome = estate.recompute_all_merkle_roots_until(NOW + 1000, &|| true).unwrap();
    assert!(outcome.completed);
    assert_eq!(outcome.finished_container_ids, walk);
    for (id, row) in recompute_rows(&ns, &all) {
        assert_eq!(row.merkle_root, expected[&id].merkle_root);
    }
    estate.recompute_all_merkle_roots(NOW + 1000).unwrap();
    for (id, row) in recompute_rows(&ns, &all) {
        assert_eq!(row.merkle_root, expected[&id].merkle_root);
    }
}

#[test]
fn recompute_until_immediate_stop_writes_nothing() {
    let db = TempDb::new();
    let (estate, ns, _) = seeded_recompute_estate(&db);
    let (_, all) = recompute_walk(&ns);
    let before = recompute_rows(&ns, &all);
    let outcome = estate.recompute_all_merkle_roots_until(NOW + 1000, &|| false).unwrap();
    assert!(!outcome.completed);
    assert!(outcome.finished_container_ids.is_empty());
    assert_eq!(recompute_rows(&ns, &all), before);
}
