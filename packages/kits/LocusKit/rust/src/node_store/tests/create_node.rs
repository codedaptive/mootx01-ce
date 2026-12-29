// codechi:test rit
use super::support::make_store;
use crate::error::LocusKitError;
use crate::node_store::{NodeStore, T_NODES};
use crate::schema;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::storage::Storage;
use persistence_kit::types::TypedValue;
use std::collections::BTreeMap;
use std::sync::Arc;
use uuid::Uuid;

#[test]
fn create_wing_and_room() {
    let store = make_store();
    let root = store.create_root("Estate", 1000).unwrap();
    let wing = store.create_node("My Wing", root.id, 1001).unwrap();
    assert_eq!(wing.depth, 1);
    assert_eq!(wing.display_name, "My Wing");
    assert_eq!(wing.lookup_name, "my wing");

    let room = store.create_node("Room A", wing.id, 1002).unwrap();
    assert_eq!(room.depth, 2);
    assert_eq!(room.display_name, "Room A");
    assert_eq!(room.lookup_name, "room a");
}

#[test]
fn create_on_demand_resolution_returns_existing() {
    let store = make_store();
    let root = store.create_root("Estate", 1000).unwrap();
    let w1 = store.create_node("Wing", root.id, 1001).unwrap();
    let w2 = store.create_node("  WING  ", root.id, 1002).unwrap();
    // Same lookup_name after normalization — returns existing.
    assert_eq!(w1.id, w2.id);
    // First-writer casing preserved.
    assert_eq!(w2.display_name, "Wing");
}

#[test]
fn depth_exceeds_maximum() {
    let store = make_store();
    let root = store.create_root("Estate", 1000).unwrap();
    let wing = store.create_node("Wing", root.id, 1001).unwrap();
    let room = store.create_node("Room", wing.id, 1002).unwrap();
    // Depth 3 is a chest (ADR-026): admitted under a room.
    let chest = store.create_node("Chest", room.id, 1003).unwrap();
    assert_eq!(chest.depth, 3);
    // Chests never nest: depth 4 is refused (I-NT-2 max 3).
    let err = store.create_node("Sub", chest.id, 1004).unwrap_err();
    match err {
        LocusKitError::InvalidContent(msg) => {
            assert!(msg.contains("I-NT-2"), "expected I-NT-2: {}", msg);
        }
        _ => panic!("expected InvalidContent, got {:?}", err),
    }
}

#[test]
fn parent_must_exist() {
    let store = make_store();
    let fake_parent = Uuid::new_v4();
    let err = store.create_node("Wing", fake_parent, 1000).unwrap_err();
    match err {
        LocusKitError::InvalidContent(msg) => {
            assert!(msg.contains("I-NT-5"), "expected I-NT-5: {}", msg);
        }
        _ => panic!("expected InvalidContent, got {:?}", err),
    }
}

/// Cross-leg estate: the Swift leg stores node ids as UPPERCASE
/// `UUID().uuidString` text. Resolution and create-on-demand must see
/// those rows (a lowercase-only equality probe would report a false I-NT-5
/// on every capture into a Swift-written estate).
#[test]
fn resolves_swift_uppercase_node_rows() {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    storage.open(&schema::schema()).unwrap();
    let store = NodeStore::new(Arc::clone(&storage), None);

    let root_id = Uuid::new_v4();
    let wing_id = Uuid::new_v4();
    let hlc = store.generate_hlc(1_000).unwrap();
    for (id, parent, name, lookup, depth) in [
        (root_id, None, "Estate", "estate", 0i64),
        (wing_id, Some(root_id), "Agentic Memory", "agentic memory", 1),
    ] {
        let mut values = BTreeMap::new();
        values.insert("id".into(), TypedValue::Text(id.to_string().to_uppercase()));
        if let Some(parent) = parent {
            values.insert(
                "parent_id".into(),
                TypedValue::Text(parent.to_string().to_uppercase()),
            );
        }
        values.insert("display_name".into(), TypedValue::Text(name.into()));
        values.insert("lookup_name".into(), TypedValue::Text(lookup.into()));
        values.insert("depth".into(), TypedValue::Int(depth));
        values.insert("lifecycle".into(), TypedValue::Int(0));
        values.insert("created_hlc".into(), TypedValue::Hlc(hlc));
        values.insert("created_at".into(), TypedValue::Timestamp(1_000));
        values.insert("updated_at".into(), TypedValue::Timestamp(1_000));
        storage.row_store().insert(T_NODES, values).unwrap();
    }

    // get_node sees the uppercase root row.
    assert!(store.get_node(root_id).unwrap().is_some(), "root must resolve");
    // Create-on-demand resolves the EXISTING uppercase wing instead of
    // failing I-NT-5 or inserting a duplicate.
    let wing = store.create_node("Agentic Memory", root_id, 2_000).unwrap();
    assert_eq!(wing.id, wing_id, "existing Swift-cased wing must be returned");
    assert_eq!(store.child_nodes(root_id).unwrap().len(), 1, "no duplicate wing");
    // A room created under it resolves the uppercase parent.
    let room = store.create_node("general", wing_id, 2_001).unwrap();
    assert_eq!(room.parent_id, Some(wing_id));
}
