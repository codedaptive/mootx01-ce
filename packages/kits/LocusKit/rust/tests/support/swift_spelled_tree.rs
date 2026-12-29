//! A node tree with uppercase TEXT ids and parent references
//! (`UUID.uuidString`), the spelling the Swift store writes, read by Rust. The
//! rows are inserted through the row store with exactly those bytes, the path
//! the Swift store takes. Shared by the SQLite case (`id_lookup_both_spellings.rs`)
//! and the live PostgreSQL case (`postgres_live_tests/swift_spelled_tree.rs`).
//!
//! Every id and name is fresh per run and every count is taken inside the
//! tree's own wing and room: the live case runs on a database earlier runs
//! and concurrent cases also write, so no fixed id and no database-wide
//! count can be assumed.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::estate::Estate;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use locus_kit::node::Node;
use locus_kit::node_store::NodeStore;
use persistence_kit::predicate::StoragePredicate;
use persistence_kit::storage::Storage;
use persistence_kit::types::{Column, TypedValue};
use substrate_types::hlc::HLCGenerator;
use uuid::Uuid;

const NOW: i64 = 1_700_000_000_000;

/// A node row as Swift writes it: uppercase `id` and `parent_id` text.
fn insert_node(storage: &Arc<dyn Storage>, id: Uuid, parent: Uuid, name: &str, depth: i64, at: i64) {
    let mut clock = HLCGenerator::new(0);
    let mut values = BTreeMap::new();
    values.insert("id".to_string(), TypedValue::Text(id.to_string().to_uppercase()));
    values.insert("parent_id".to_string(), TypedValue::Text(parent.to_string().to_uppercase()));
    values.insert("display_name".to_string(), TypedValue::Text(name.to_string()));
    values.insert("lookup_name".to_string(), TypedValue::Text(Node::normalize_lookup_name(name)));
    values.insert("depth".to_string(), TypedValue::Int(depth));
    values.insert("lifecycle".to_string(), TypedValue::Int(0));
    values.insert("created_hlc".to_string(), TypedValue::Hlc(clock.send(at).expect("the fixture clock draws")));
    values.insert("created_at".to_string(), TypedValue::Timestamp(at));
    values.insert("updated_at".to_string(), TypedValue::Timestamp(at));
    storage.row_store().insert("nodes", values).expect("insert node");
}

fn set_drawer(storage: &Arc<dyn Storage>, drawer_id: &str, column: &str, text: String) {
    let mut values = BTreeMap::new();
    values.insert(column.to_string(), TypedValue::Text(text));
    let n = storage
        .row_store()
        .update("drawers", values, &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(drawer_id.to_string())))
        .expect("update drawer");
    assert_eq!(n, 1, "one drawer row rewritten");
}

fn frame(content: &str, wing: &str, room: &str) -> CaptureFrame {
    let mut f = CaptureFrame::new(
        content, CaptureChannel::Typed, room, LatticeAnchor::udc("0"), "test-agent", "test-embed-v1");
    f.wing = Some(wing.to_string());
    f
}

/// Builds the tree on `store` and checks every Rust lookup over it.
pub fn verify(store: Arc<dyn DrawerStore>) {
    let storage = store.storage().expect("storage");
    let estate = Estate::create(store.clone(), OwnerCredentials::new("owner"), None).expect("estate");
    let nodes = NodeStore::new(storage.clone(), None);
    let root = nodes.root_node().expect("root").expect("a root");
    let (wing, room, chest) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    let run = Uuid::new_v4().simple().to_string();
    let wing_name = format!("Swift Wing {run}");
    let room_name = format!("Swift Room {run}");
    insert_node(&storage, wing, root.id, &wing_name, 1, NOW + 1);
    insert_node(&storage, room, wing, &room_name, 2, NOW + 2);

    // NodeStore id lookups, which match both spellings.
    assert_eq!(nodes.get_node(wing).unwrap().and_then(|n| n.parent_id), Some(root.id), "get_node");
    assert!(nodes.child_nodes(root.id).unwrap().iter().any(|n| n.id == wing), "child_nodes of root");
    assert_eq!(nodes.child_nodes(wing).unwrap().iter().map(|n| n.id).collect::<Vec<_>>(), vec![room]);
    assert_eq!(nodes.find_node(&room_name.to_lowercase(), wing).unwrap().map(|n| n.id), Some(room), "find_node");

    // A Rust capture into the Swift-written wing and room creates no node.
    // The root's children counted by this run's wing name only: concurrent
    // cases add other wings under the shared root.
    let tree = || vec![
        nodes.child_nodes(root.id).unwrap().iter().filter(|n| n.display_name == wing_name).count(),
        nodes.child_nodes(wing).unwrap().len(),
        nodes.child_nodes(room).unwrap().len(),
    ];
    let before = tree();
    let first = estate.capture(frame("swift spelled first", &wing_name, &room_name), NOW + 10).expect("first");
    let second = estate.capture(frame("swift spelled second", &wing_name, &room_name), NOW + 11).expect("second");
    assert_eq!(tree(), before, "no twin node");
    assert_eq!(Uuid::parse_str(&first.parent_node_id).ok(), Some(room), "filed under the Swift room");
    // An empty chest under the room, inserted after the captures so they file
    // on the room itself.
    insert_node(&storage, chest, room, &"f".repeat(128), NodeStore::CHEST_DEPTH as i64, NOW + 3);
    assert_eq!(nodes.active_chests(room).unwrap().iter().map(|n| n.id).collect::<Vec<_>>(), vec![chest]);
    // The second drawer's parent reference, in the uppercase spelling.
    let upper_room = room.to_string().to_uppercase();
    set_drawer(&storage, &second.id, "parent_node_id", upper_room.clone());

    // Scoped reads over both drawers.
    assert_eq!(store.drawers_in_wing(&wing_name).unwrap().len(), 2, "drawers_in_wing");
    assert_eq!(store.drawers_in_wing_room(&wing_name, &room_name).unwrap().len(), 2, "drawers_in_wing_room");
    assert_eq!(estate.drawers_in_container(&upper_room).unwrap().len(), 2, "drawers_in_container upper");
    assert_eq!(estate.drawers_in_container(&room.to_string()).unwrap().len(), 2, "drawers_in_container lower");
    let wings: Vec<_> = store.list_wings().unwrap().into_iter().filter(|w| w.name == wing_name).collect();
    assert_eq!(wings.iter().map(|w| (w.drawer_count, w.room_count)).collect::<Vec<_>>(), vec![(2, 1)], "list_wings");
    assert_eq!(store.list_rooms(Some(&wing_name)).unwrap().iter().map(|r| r.drawer_count).collect::<Vec<_>>(), vec![2]);
    assert_eq!(estate.containers_in(&wing_name, &room_name).unwrap().first().map(|c| c.count), Some(2), "containers_in");

    // Name resolution answers under each spelling the caller supplied.
    let lower_room = room.to_string();
    let upper_chest = chest.to_string().to_uppercase();
    let names = estate
        .resolve_drawer_node_names(&[upper_room.clone(), lower_room.clone(), upper_chest.clone()])
        .expect("names");
    let want = Some(&(wing_name.clone(), room_name.clone()));
    assert_eq!(names.get(&upper_room), want, "upper key");
    assert_eq!(names.get(&lower_room), want, "lower key");
    assert_eq!(names.get(&upper_chest), want, "chest resolves to its room");

    // One lineage held in both spellings: the first row lowercase, the second
    // uppercase.
    let lineage = Uuid::new_v4();
    set_drawer(&storage, &first.id, "lineageID", lineage.to_string());
    set_drawer(&storage, &second.id, "lineageID", lineage.to_string().to_uppercase());
    assert_eq!(
        store.living_successor_in_lineage(&lineage.to_string(), &first.id).unwrap(),
        Some(second.id.clone()),
        "living_successor_in_lineage"
    );
    let chain: BTreeSet<String> = estate.lineage_chain(&first.id).unwrap().into_iter().collect();
    assert_eq!(chain, [first.id.clone(), second.id.clone()].into_iter().collect(), "lineage_chain");
    // The excluded row is excluded in every spelling: alone in its lineage, a
    // row named by the uppercase spelling of its id has no successor.
    let alone = Uuid::new_v4();
    set_drawer(&storage, &first.id, "lineageID", alone.to_string());
    assert_eq!(
        store.living_successor_in_lineage(&alone.to_string(), &first.id.to_uppercase()).unwrap(),
        None,
        "exclusion in every spelling"
    );
}
