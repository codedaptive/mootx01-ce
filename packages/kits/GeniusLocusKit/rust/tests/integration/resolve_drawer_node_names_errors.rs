//! `EstateCoordinator::try_resolve_drawer_node_names` error paths: a stale handle
//! gives `EstateNotOpen`, a `NodeStore` read failure (parent node, chest's room
//! or room's wing) gives `Verb(UnderlyingEstateFailure)`, unknown and malformed
//! ids stay absent, and a missing wing resolves the room with wing "".

use std::{collections::BTreeMap, sync::Arc};

use genius_locus_kit::{EstateCoordinator, EstateHandle, VerbDispatchError, VerbError};
use locus_kit::{
    drawer_store::DrawerStore,
    drawer_store_inmemory::InMemoryDrawerStore,
    estate_types::OwnerCredentials,
};
use persistence_kit::{row_store::RowStore, types::TypedValue};

const NOW: i64 = 1_700_000_000;
const WING: &str = "10000000-0000-4000-8000-000000000001";
const ROOM: &str = "10000000-0000-4000-8000-000000000002";
const CHEST: &str = "10000000-0000-4000-8000-000000000003";

fn open_one() -> (EstateCoordinator, EstateHandle, Arc<dyn DrawerStore>) {
    let mut coordinator = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coordinator
        .open(Arc::clone(&store), OwnerCredentials::new("node-names-test"), 0, 100)
        .expect("open estate");
    (coordinator, handle, store)
}

fn insert_node(rows: &dyn RowStore, id: &str, parent: Option<&str>, depth: i64, corrupt: bool) {
    let mut values = BTreeMap::from([
        ("id".to_string(), TypedValue::Text(id.to_string())),
        ("depth".to_string(), TypedValue::Int(depth)),
        ("display_name".to_string(), TypedValue::Text("Room name".to_string())),
        ("created_hlc".to_string(), if corrupt { TypedValue::Text("invalid".into()) } else { TypedValue::Int(0) }),
    ]);
    if let Some(parent) = parent {
        values.insert("parent_id".to_string(), TypedValue::Text(parent.to_string()));
    }
    rows.insert("nodes", values).expect("insert node fixture");
}

#[test]
fn closed_handle_returns_estate_not_open() {
    let (mut coordinator, handle, _) = open_one();
    coordinator.close(&handle).expect("close estate");
    assert!(matches!(
        coordinator.try_resolve_drawer_node_names(&handle, &[ROOM.to_string()]),
        Err(VerbDispatchError::EstateNotOpen { estate_uuid }) if estate_uuid == handle.estate_uuid
    ));
}

#[test]
fn handle_never_opened_in_coordinator_returns_estate_not_open() {
    let (_, handle, _) = open_one();
    let other = EstateCoordinator::new();
    assert!(matches!(
        other.try_resolve_drawer_node_names(&handle, &[ROOM.to_string()]),
        Err(VerbDispatchError::EstateNotOpen { estate_uuid }) if estate_uuid == handle.estate_uuid
    ));
}

#[test]
fn unknown_and_malformed_ids_are_absent() {
    let (coordinator, handle, _) = open_one();
    let ids = [ROOM.to_string(), "not-a-uuid".to_string()];
    let names = coordinator.try_resolve_drawer_node_names(&handle, &ids).expect("resolve names");
    assert!(!names.contains_key(&ids[0]));
    assert!(!names.contains_key(&ids[1]));
}

#[test]
fn missing_wing_still_resolves_room_with_empty_wing() {
    let (coordinator, handle, store) = open_one();
    let rows = store.storage().expect("in-memory storage").row_store();
    insert_node(rows.as_ref(), ROOM, Some(WING), 2, false);
    let names = coordinator.try_resolve_drawer_node_names(&handle, &[ROOM.to_string()]).expect("resolve names");
    assert_eq!(names.get(ROOM), Some(&(String::new(), "Room name".to_string())));
}

fn assert_decode_error(corrupt_id: &str, requested_id: &str) {
    let (coordinator, handle, store) = open_one();
    let rows = store.storage().expect("in-memory storage").row_store();
    insert_node(rows.as_ref(), WING, None, 1, corrupt_id == WING);
    insert_node(rows.as_ref(), ROOM, Some(WING), 2, corrupt_id == ROOM);
    insert_node(rows.as_ref(), CHEST, Some(ROOM), 3, corrupt_id == CHEST);
    assert!(matches!(
        coordinator.try_resolve_drawer_node_names(&handle, &[requested_id.to_string()]),
        Err(VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure { .. }))
    ));
}

#[test]
fn parent_node_decode_error_is_returned() {
    assert_decode_error(ROOM, ROOM);
}

#[test]
fn chest_room_decode_error_is_returned() {
    assert_decode_error(ROOM, CHEST);
}

#[test]
fn room_wing_decode_error_is_returned() {
    assert_decode_error(WING, ROOM);
}
