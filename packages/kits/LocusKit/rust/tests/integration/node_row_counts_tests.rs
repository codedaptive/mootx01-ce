use std::sync::Arc;

use crate::scratch::ScratchDir;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate::Estate;
use locus_kit::estate_types::OwnerCredentials;

#[test]
fn counts_include_tombstoned_node_rows() {
    const NOW: i64 = 1_700_000_000;
    let scratch = ScratchDir::new("node-row-counts");
    let path = scratch.file("estate.db");
    let store: Arc<dyn DrawerStore> =
        Arc::new(SqliteDrawerStore::from_path(&path, NOW, None, 5.0).unwrap());
    let estate = Estate::create(store, OwnerCredentials::new("owner"), None).unwrap();
    let nodes = estate.node_store().unwrap();
    let root = match nodes.root_node().unwrap() {
        Some(root) => root,
        None => nodes.create_root("Estate", NOW).unwrap(),
    };
    let base = estate.count_node_rows().unwrap();
    let tomb_base = estate.count_tombstoned_node_rows().unwrap();

    let node = nodes.create_node("Wing", root.id, NOW + 1).unwrap();
    assert_eq!(estate.count_node_rows().unwrap(), base + 1);
    assert_eq!(estate.count_tombstoned_node_rows().unwrap(), tomb_base);

    nodes.tombstone_node(node.id, NOW + 2).unwrap();
    assert_eq!(estate.count_node_rows().unwrap(), base + 1);
    assert_eq!(estate.count_tombstoned_node_rows().unwrap(), tomb_base + 1);
}
