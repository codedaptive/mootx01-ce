// codechi:test zit
//! Drawers, manifest, meta and tunnels survive a reopen from disk.

use locus_kit::drawer_store::DrawerStore;
use locus_kit::manifest::ManifestKey;
use locus_kit::tunnel::Tunnel;

use super::support::{NOW, TempDb, open_sqlite, tid, sample_drawer_with_nodes};

// ---------------------------------------------------------------------------
// § 8 — SQLite-specific: reopen-from-disk round-trip
//
// These tests are the distinguishing property of `SqliteDrawerStore`:
// data written in one process lifetime survives a drop+reopen.
// ---------------------------------------------------------------------------

#[test]
fn drawer_survives_drop_and_reopen() {
    let db = TempDb::new();
    {
        let store = open_sqlite(db.path());
        let d = sample_drawer_with_nodes(&store, "d1", "w", "k", "hello world");
        store.add_drawer(&d, NOW).unwrap();
        // store is dropped here; the SQLite connection closes.
    }
    // Reopen the same path. Nodes persist to the same SQLite file.
    let store2 = open_sqlite(db.path());
    let back = store2.get_drawer(&tid("d1")).unwrap().unwrap();
    assert_eq!(back.content, "hello world");
    // wing/room resolved from node tree, not stored on Drawer.
    let names = store2.resolve_node_names(&[back.parent_node_id.clone()]).unwrap();
    let (wing, room) = names.get(&back.parent_node_id).expect("node must resolve after reopen");
    assert_eq!(wing, "w");
    assert_eq!(room, "k");
}

#[test]
fn manifest_estate_uuid_preserved_across_reopen() {
    let db = TempDb::new();
    let uuid_a = {
        let store = open_sqlite(db.path());
        store.read_manifest().unwrap().estate_uuid
    };
    // Second open must see the same estate_uuid written on first open.
    let store2 = open_sqlite(db.path());
    let uuid_b = store2.read_manifest().unwrap().estate_uuid;
    assert_eq!(uuid_a, uuid_b, "estate_uuid must be stable across reopens");
}

#[test]
fn set_meta_survives_reopen() {
    let db = TempDb::new();
    {
        let store = open_sqlite(db.path());
        store
            .set_meta(ManifestKey::EstateName.as_str(), "reopened_estate")
            .unwrap();
    }
    let store2 = open_sqlite(db.path());
    assert_eq!(
        store2.read_manifest().unwrap().estate_name,
        "reopened_estate"
    );
}

#[test]
fn tunnel_survives_reopen() {
    let db = TempDb::new();
    {
        let store = open_sqlite(db.path());
        let t = Tunnel::new(
            "t1".to_string(),
            "w".to_string(),
            "k".to_string(),
            "w".to_string(),
            "p".to_string(),
            "supplies".to_string(),
            "alice".to_string(),
            NOW,
        );
        store.add_tunnel(&t).unwrap();
    }
    let store2 = open_sqlite(db.path());
    let from = store2.tunnels_from_wing("w").unwrap();
    assert_eq!(from.len(), 1, "tunnel must survive disk round-trip");
}
