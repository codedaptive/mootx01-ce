use crate::node::Node;
use crate::node_store::NodeStore;
use crate::schema;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::storage::Storage;
use std::sync::Arc;
use uuid::Uuid;

pub(super) fn make_store() -> NodeStore {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    storage.open(&schema::schema()).unwrap();
    NodeStore::new(storage, None)
}

/// Shared test-skeleton helper: root + wing + room.
pub(crate) struct NodeSkeleton {
    pub store: NodeStore,
    pub root: Node,
    pub wing: Node,
    pub room: Node,
}

/// Stand up a fresh InMemory-backed NodeStore with root, one wing,
/// one room. Available to all in-crate tests.
pub(crate) fn make_skeleton() -> NodeSkeleton {
    make_skeleton_with_names("Default Wing", "Default Room")
}

pub(crate) fn make_skeleton_with_names(
    wing_name: &str,
    room_name: &str,
) -> NodeSkeleton {
    let store = make_store();
    let root = store.create_root("Estate", 1000).unwrap();
    let wing = store.create_node(wing_name, root.id, 1001).unwrap();
    let room = store.create_node(room_name, wing.id, 1002).unwrap();
    NodeSkeleton { store, root, wing, room }
}
