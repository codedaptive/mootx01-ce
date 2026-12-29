// codechi:test zit
use locus_kit::drawer_store::DrawerStore;
use persistence_kit::types::TypedValue;
use std::collections::BTreeMap;
use substrate_types::merkle_root::MerkleRoot;
use uuid::Uuid;
use super::support::{NOW, TempDb, make_estate, node_store_from, make_capture_frame};

#[test]
fn direct_rollup_produces_correct_cascade() {
    let db = TempDb::new();
    let (estate, store) = make_estate(&db);
    let ns = node_store_from(&store);

    let d1 = estate
        .capture(make_capture_frame("seed drawer", "Science", "Lab"), NOW)
        .unwrap();
    let room_node_id = Uuid::parse_str(&d1.parent_node_id).unwrap();

    let room_node = ns.get_node(room_node_id).unwrap().unwrap();
    let wing_id = room_node.parent_id.unwrap();
    ns.update_merkle_root(room_node_id, &MerkleRoot::EMPTY, NOW + 1)
        .unwrap();
    ns.update_merkle_root(wing_id, &MerkleRoot::EMPTY, NOW + 1)
        .unwrap();
    let root = ns.root_node().unwrap().unwrap();
    ns.update_merkle_root(root.id, &MerkleRoot::EMPTY, NOW + 1)
        .unwrap();

    let raw_id = Uuid::new_v4().to_string();
    let storage = store.storage().unwrap();
    let mut vals = BTreeMap::new();
    vals.insert("id".into(), TypedValue::Text(raw_id));
    vals.insert("content".into(), TypedValue::Text("raw-inserted drawer".into()));
    vals.insert("parent_node_id".into(), TypedValue::Text(room_node_id.to_string()));
    vals.insert("addedBy".into(), TypedValue::Text("test".into()));
    vals.insert("filedAt".into(), TypedValue::Timestamp(NOW + 2));
    vals.insert("eventTime".into(), TypedValue::Timestamp(NOW + 2));
    vals.insert("embeddingModelID".into(), TypedValue::Text("test-model".into()));
    vals.insert("provenance".into(), TypedValue::Int(0));
    vals.insert("adjectiveBitmap".into(), TypedValue::Int(0));
    vals.insert("operationalBitmap".into(), TypedValue::Int(0));
    vals.insert("lineageID".into(), TypedValue::Text(String::new()));
    vals.insert("udcCode".into(), TypedValue::Text(String::new()));
    storage.row_store().insert("drawers", vals).unwrap();

    estate
        .rollup_merkle_roots(room_node_id, NOW + 3)
        .unwrap();

    let updated_room = ns.get_node(room_node_id).unwrap().unwrap();
    assert!(
        updated_room.merkle_root.is_some(),
        "room merkle_root must be set"
    );
    assert_ne!(
        updated_room.merkle_root.unwrap(),
        MerkleRoot::EMPTY,
        "room merkle_root must not be EMPTY"
    );

    let updated_wing = ns.get_node(wing_id).unwrap().unwrap();
    assert!(
        updated_wing.merkle_root.is_some(),
        "wing merkle_root must be set"
    );
    assert_ne!(
        updated_wing.merkle_root.unwrap(),
        MerkleRoot::EMPTY,
        "wing merkle_root must not be EMPTY"
    );

    let updated_root = ns.root_node().unwrap().unwrap();
    assert!(
        updated_root.merkle_root.is_some(),
        "estate root merkle_root must be set"
    );
    assert_ne!(
        updated_root.merkle_root.unwrap(),
        MerkleRoot::EMPTY,
        "estate root merkle_root must not be EMPTY"
    );
}

#[test]
fn rollup_with_missing_room_returns_gracefully() {
    let db = TempDb::new();
    let (estate, _store) = make_estate(&db);

    let result = estate.rollup_merkle_roots(Uuid::new_v4(), NOW + 200);
    assert!(
        result.is_ok(),
        "rollup with nonexistent room must return Ok, not panic or error"
    );
}
