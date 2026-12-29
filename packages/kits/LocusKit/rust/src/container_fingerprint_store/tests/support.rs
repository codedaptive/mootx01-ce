use super::*;

pub(super) fn open_store() -> ContainerFingerprintStore {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    ContainerFingerprintStore::new(storage).unwrap()
}

/// Build a test drawer whose `parent_node_id` encodes the wing/room
/// pair so the companion `test_node_names` map can resolve it back.
pub(super) fn drawer_with(wing: &str, room: &str, adj: i64, op: i64, prov: i64) -> Drawer {
    let synthetic_id = format!("{}::{}", wing, room);
    let mut d = Drawer::new("d", "c", &synthetic_id, "alice", 0, "test-v1");
    d.adjective_bitmap = adj;
    d.operational_bitmap = op;
    d.provenance = prov;
    d
}

/// Build the node-names map corresponding to the synthetic
/// parent_node_ids produced by `drawer_with`.
pub(super) fn test_node_names(drawers: &[Drawer]) -> BTreeMap<String, (String, String)> {
    let mut map = BTreeMap::new();
    for d in drawers {
        if let Some((wing, room)) = d.parent_node_id.split_once("::") {
            map.insert(
                d.parent_node_id.clone(),
                (wing.to_string(), room.to_string()),
            );
        }
    }
    map
}

/// A SQLite estate file opened twice, as two processes (or a daemon and
/// an importer) open it: two connections, two stores. Fields drop in
/// declaration order, so both stores close before `_scratch` removes the
/// directory that holds the file.
pub(super) struct TwoConnections {
    pub(super) a: ContainerFingerprintStore,
    pub(super) b: ContainerFingerprintStore,
    _scratch: ScratchDir,
}

pub(super) fn two_connections() -> TwoConnections {
    use persistence_kit::storage::{BackendConfiguration, EstateConfiguration};
    use persistence_kit::SqliteStorage;
    let scratch = ScratchDir::new("container-fp-concurrent");
    let path = scratch.file("estate.sqlite");
    let estate = Uuid::new_v4();
    let open = || -> ContainerFingerprintStore {
        let config = EstateConfiguration::new(
            estate,
            BackendConfiguration::Sqlite { path: path.clone(), busy_timeout_secs: 30.0 },
        );
        ContainerFingerprintStore::new(Arc::new(SqliteStorage::new(config).unwrap())).unwrap()
    };
    let a = open();
    let b = open();
    TwoConnections { a, b, _scratch: scratch }
}
