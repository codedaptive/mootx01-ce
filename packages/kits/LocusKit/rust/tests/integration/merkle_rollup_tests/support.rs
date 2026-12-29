use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate::Estate;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use locus_kit::node_store::NodeStore;
use std::sync::Arc;
use crate::scratch::ScratchDir;

pub(super) const NOW: i64 = 1_700_000_000;

pub(super) struct TempDb {
    path: String,
    _scratch: ScratchDir,
}

impl TempDb {
    pub(super) fn new() -> Self {
        let scratch = ScratchDir::new("merkle-rollup");
        let path = scratch.file("merkle_rollup_test.db");
        TempDb { path, _scratch: scratch }
    }

    pub(super) fn path(&self) -> &str {
        &self.path
    }
}

pub(super) fn make_estate(db: &TempDb) -> (Estate, Arc<SqliteDrawerStore>) {
    let store = Arc::new(
        SqliteDrawerStore::from_path(db.path(), NOW, None, 5.0).unwrap(),
    );
    let estate = Estate::create(
        store.clone(),
        OwnerCredentials::new("test-merkle"),
        None,
    )
    .unwrap();
    (estate, store)
}

pub(super) fn node_store_from(store: &Arc<SqliteDrawerStore>) -> NodeStore {
    let storage = store.storage().expect("storage must be available");
    NodeStore::new(storage, None)
}

pub(super) fn make_capture_frame(content: &str, wing: &str, room: &str) -> CaptureFrame {
    let mut frame = CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        room,
        LatticeAnchor::udc("001"),
        "test",
        "test-model",
    );
    frame.wing = Some(wing.to_string());
    frame
}

pub(super) fn seeded_recompute_estate(db: &TempDb) -> (Estate, NodeStore, Vec<String>) {
    let (estate, store) = make_estate(db);
    let ns = node_store_from(&store);
    let mut ids = Vec::new();
    for wing in 0..2 {
        for room in 0..2 {
            let wing = format!("W{wing}");
            let room = format!("R{room}");
            let drawer = estate.capture(make_capture_frame("direct", &wing, &room), NOW).unwrap();
            let room_id = uuid::Uuid::parse_str(&drawer.parent_node_id).unwrap();
            ids.push(drawer.id);
            let contents = [format!("first chest {wing} {room}"), format!("second chest {wing} {room}")];
            let keys = contents.each_ref().map(|content| {
                engram_lib::chest_placement::key(&substrate_ml::content_fingerprint::fingerprint(content)).hex()
            });
            assert_ne!(keys[0], keys[1]);
            let chests = keys.each_ref().map(|key| ns.create_chest(room_id, key, NOW + 1).unwrap());
            for (content, chest) in contents.iter().zip(chests) {
                let drawer = estate.capture(make_capture_frame(content, &wing, &room), NOW + 2).unwrap();
                assert_eq!(drawer.parent_node_id, chest.id.to_string());
                ids.push(drawer.id);
            }
        }
    }
    (estate, ns, ids)
}

pub(super) fn recompute_walk(ns: &NodeStore) -> (Vec<uuid::Uuid>, Vec<uuid::Uuid>) {
    let root = ns.root_node().unwrap().unwrap();
    let mut all = vec![root.id];
    let mut containers = Vec::new();
    for wing in ns.child_nodes(root.id).unwrap() {
        all.push(wing.id);
        for room in ns.child_nodes(wing.id).unwrap() {
            for chest in ns.active_chests(room.id).unwrap() {
                containers.push(chest.id);
                all.push(chest.id);
            }
            containers.push(room.id);
            all.push(room.id);
        }
    }
    (containers, all)
}

pub(super) fn recompute_rows(ns: &NodeStore, ids: &[uuid::Uuid]) -> std::collections::BTreeMap<uuid::Uuid, locus_kit::node::Node> {
    ids.iter().map(|id| (*id, ns.get_node(*id).unwrap().unwrap())).collect()
}
