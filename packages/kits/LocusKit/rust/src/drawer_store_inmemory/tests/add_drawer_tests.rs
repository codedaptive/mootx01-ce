// codechi:test zit
//! `add_drawer`: the round trip and its refusals (empty parent node id, secret plus exportable).
use super::*;

// -----------------------------------------------------------------
// Drawer CRUD
// -----------------------------------------------------------------

#[test]
fn add_drawer_then_get_round_trips() {
    let store = open_store();
    let d = sample_drawer("d1", "w", "kitchen", "hello");
    store.add_drawer(&d, NOW).unwrap();
    let back = store.get_drawer(&tid("d1")).unwrap().unwrap();
    assert_eq!(back.content, "hello");
    // wing/room are not stored in the drawers table; they read back empty
    // and production paths fill them by a node-tree JOIN at fetch time.
    assert_eq!(back.parent_node_id, d.parent_node_id);
}

#[test]
fn add_drawer_rejects_empty_parent_node_id() {
    let store = open_store();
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
    let store = open_store();
    let mut d = sample_drawer("d-bad", "w", "kitchen", "secret stuff");
    d.adjective_bitmap = (AdjectiveSensitivity::Secret.raw_value() << 6)
        | (AdjectiveExportability::Public.raw_value() << 12);
    let err = store.add_drawer(&d, NOW).unwrap_err();
    match err {
        LocusKitError::InvalidContent(msg) => {
            // The gate's prior==None branch runs ForbiddenCombinations,
            // catching I-22 (secret + exportable) on the capture event.
            assert!(
                msg.contains("I-22"),
                "expected I-22 gate rejection, got: {}",
                msg
            );
        }
        other => panic!("expected InvalidContent (gate rejection), got {:?}", other),
    }
    // The capture was rejected, so neither row nor audit event landed.
    assert!(store.get_drawer(&tid("d-bad")).unwrap().is_none());
}
