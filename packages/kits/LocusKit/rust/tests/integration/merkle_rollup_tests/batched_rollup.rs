// codechi:test zit
use locus_kit::drawer_store::DrawerStore;
use locus_kit::node_store::NodeStore;
use persistence_kit::types::TypedValue;
use persistence_kit::{Column, StoragePredicate};
use std::collections::BTreeMap;
use substrate_types::merkle_root::MerkleRoot;
use uuid::Uuid;
use super::support::{NOW, TempDb, make_estate, node_store_from, make_capture_frame};

#[test]
fn batched_rollup_across_wings_equals_full_recompute() {
    let db = TempDb::new();
    let (estate, store) = make_estate(&db);
    let ns = node_store_from(&store);
    let mut ids = Vec::new();
    for wing in 0..6 {
        for room in 0..2 {
            let d = estate
                .capture(
                    make_capture_frame(&format!("wing {wing} room {room}"), &format!("W{wing}"), &format!("R{room}")),
                    NOW + (wing * 2 + room) as i64,
                )
                .unwrap();
            ids.push(d.id);
        }
    }
    estate.rollup_rooms_for_drawers(&ids).unwrap();
    let batched = all_merkle_roots(&ns);
    estate.recompute_all_merkle_roots(NOW + 100).unwrap();
    let recomputed = all_merkle_roots(&ns);
    assert_eq!(batched, recomputed);
    assert!(batched.len() >= 1 + 6 + 12);
    let root = ns.root_node().unwrap().unwrap();
    assert!(root.merkle_root.is_some() && root.merkle_root.unwrap() != MerkleRoot::EMPTY);
}

#[test]
fn lineage_expunge_rolls_up_every_scrubbed_room() {
    let db = TempDb::new();
    let (estate, store) = make_estate(&db);
    let ns = node_store_from(&store);
    let head = estate.capture(make_capture_frame("head in W0", "W0", "R0"), NOW).unwrap();
    let sibling = estate.capture(make_capture_frame("sibling in W1", "W1", "R1"), NOW + 1).unwrap();
    let storage = store.storage().unwrap();
    let by_id = |id: &str| StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(id.to_string()));
    let lineage = storage.row_store().query("drawers", Some(&by_id(&head.id)), &[], Some(1), None).unwrap()
        .remove(0).values.get("lineageID").cloned().unwrap();
    storage.row_store().update("drawers", BTreeMap::from([("lineageID".to_string(), lineage)]), &by_id(&sibling.id))
        .unwrap();

    let outcome = estate.expunge(&head.id, "cross-room expunge", true, NOW + 2, true,
        locus_kit::adjectives::AdjectiveSensitivity::Secret, false).unwrap();
    assert_eq!(outcome.scrubbed_ids, vec![head.id.clone(), sibling.id.clone()], "both members scrubbed");
    let after = all_merkle_roots(&ns);
    estate.recompute_all_merkle_roots(NOW + 100).unwrap();
    assert_eq!(after, all_merkle_roots(&ns), "every scrubbed room was rolled up");
}

fn all_merkle_roots(ns: &NodeStore) -> BTreeMap<Uuid, MerkleRoot> {
    let mut out = BTreeMap::new();
    let root = ns.root_node().unwrap().unwrap();
    out.insert(root.id, root.merkle_root.unwrap_or(MerkleRoot::EMPTY));
    for wing in ns.child_nodes(root.id).unwrap() {
        out.insert(wing.id, wing.merkle_root.unwrap_or(MerkleRoot::EMPTY));
        for room in ns.child_nodes(wing.id).unwrap() {
            out.insert(room.id, room.merkle_root.unwrap_or(MerkleRoot::EMPTY));
        }
    }
    out
}
