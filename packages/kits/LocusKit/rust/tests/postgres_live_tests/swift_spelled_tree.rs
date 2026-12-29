// codechi:test zit
//! A node tree in Swift's spelling is found by every Rust lookup.

use std::sync::Arc;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_postgres::PostgresDrawerStore;
use super::support::{NOW, url};

#[test]
fn live_swift_spelled_node_tree_is_found_by_rust_lookups() {
    let Some(url) = url() else { return };
    // `verify` captures twice, which appends audit events to the shared estate.
    // Holding the process lock keeps them out of the live upgrade case's
    // audit-log count. `verify` takes no lock of its own.
    let _serial = crate::serial::global_lock();
    let store = Arc::new(PostgresDrawerStore::from_connection_string(&url, NOW, None).expect("store"));
    crate::support::swift_spelled_tree::verify(store as Arc<dyn DrawerStore>);
    eprintln!("live_swift_spelled_node_tree_is_found_by_rust_lookups: ran on PostgreSQL");
}
