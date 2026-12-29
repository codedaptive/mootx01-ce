// codechi:test zit
//! Drawer add, get and listing on `SqliteDrawerStore`.

use locus_kit::adjectives::{AdjectiveExportability, AdjectiveSensitivity};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::error::LocusKitError;

use super::support::{NOW, TempDb, open_sqlite, tid, sample_drawer, sample_drawer_with_nodes};

// ---------------------------------------------------------------------------
// § 2 — Drawer CRUD (parity)
// ---------------------------------------------------------------------------

#[test]
fn add_drawer_then_get_round_trips() {
    let db = TempDb::new();
    let store = open_sqlite(db.path());
    let d = sample_drawer_with_nodes(&store, "d1", "w", "kitchen", "hello");
    store.add_drawer(&d, NOW).unwrap();
    let back = store.get_drawer(&tid("d1")).unwrap().unwrap();
    assert_eq!(back.content, "hello");
    // wing/room resolved from node tree, not stored on Drawer.
    let names = store.resolve_node_names(&[back.parent_node_id.clone()]).unwrap();
    let (wing, room) = names.get(&back.parent_node_id).expect("node must resolve");
    assert_eq!(wing, "w");
    assert_eq!(room, "kitchen");
}

#[test]
fn add_drawer_rejects_empty_parent_node_id() {
    let db = TempDb::new();
    let store = open_sqlite(db.path());
    let mut d = sample_drawer("d1", "w", "kitchen", "hello");
    d.parent_node_id = String::new();
    let err = store.add_drawer(&d, NOW).unwrap_err();
    match err {
        LocusKitError::InvalidContent(msg) => assert!(msg.contains("parent_node_id")),
        other => panic!("expected InvalidContent, got {:?}", other),
    }
}

#[test]
fn add_drawer_rejects_secret_plus_exportable() {
    let db = TempDb::new();
    let store = open_sqlite(db.path());
    let mut d = sample_drawer("d-bad", "w", "kitchen", "secret stuff");
    // I-22: secret sensitivity + public exportability is forbidden.
    // sensitivity nibble at bits 6-11, exportability nibble at bits 12-17
    // per cookbook §2.3 adjective bitmap layout.
    d.adjective_bitmap = (AdjectiveSensitivity::Secret.raw_value() << 6)
        | (AdjectiveExportability::Public.raw_value() << 12);
    let err = store.add_drawer(&d, NOW).unwrap_err();
    match err {
        LocusKitError::InvalidContent(msg) => {
            assert!(
                msg.contains("I-22"),
                "expected I-22 gate rejection, got: {}",
                msg
            );
        }
        other => panic!("expected InvalidContent (gate rejection), got {:?}", other),
    }
    assert!(store.get_drawer(&tid("d-bad")).unwrap().is_none());
}

#[test]
fn drawers_in_wing_excludes_tombstoned_and_orders_by_content_on_equal_event_time() {
    // The read orders by (eventTime, content, id). Every row keeps the
    // event_time `Drawer::new` gave it (NOW); only filed_at differs, so
    // content ("first" before "second") decides the order.
    let db = TempDb::new();
    let store = open_sqlite(db.path());
    let mut d1 = sample_drawer_with_nodes(&store, "d1", "w", "k", "first");
    d1.filed_at = NOW + 10;
    let mut d2 = sample_drawer_with_nodes(&store, "d2", "w", "k", "second");
    d2.filed_at = NOW + 20;
    // d3 is inserted with a tombstonedAt already set — the schema
    // accepts this (it's how restore-and-read-tombstoned works). The
    // drawers_in_wing predicate filters IsNull(tombstonedAt).
    let mut d3 = sample_drawer_with_nodes(&store, "d3", "w", "k", "tombstoned");
    d3.filed_at = NOW + 30;
    d3.tombstoned_at = Some(NOW + 31);
    store.add_drawer(&d1, NOW).unwrap();
    store.add_drawer(&d2, NOW).unwrap();
    store.add_drawer(&d3, NOW).unwrap();
    let rows = store.drawers_in_wing("w").unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].id, tid("d1"));
    assert_eq!(rows[1].id, tid("d2"));
}

#[test]
fn all_drawers_includes_tombstoned() {
    let db = TempDb::new();
    let store = open_sqlite(db.path());
    let mut d1 = sample_drawer("d1", "w", "k", "live");
    d1.filed_at = NOW + 10;
    let mut d2 = sample_drawer("d2", "w", "k", "dead");
    d2.filed_at = NOW + 20;
    d2.tombstoned_at = Some(NOW + 21);
    store.add_drawer(&d1, NOW).unwrap();
    store.add_drawer(&d2, NOW).unwrap();
    let all = store.all_drawers().unwrap();
    assert_eq!(all.len(), 2);
}

#[test]
fn drawer_ids_returns_every_id() {
    let db = TempDb::new();
    let store = open_sqlite(db.path());
    store
        .add_drawer(&sample_drawer("a", "w", "k", "one"), NOW)
        .unwrap();
    store
        .add_drawer(&sample_drawer("b", "w", "k", "two"), NOW)
        .unwrap();
    let mut ids = store.drawer_ids().unwrap();
    ids.sort();
    let mut want = vec![tid("a"), tid("b")];
    want.sort();
    assert_eq!(ids, want);
}
