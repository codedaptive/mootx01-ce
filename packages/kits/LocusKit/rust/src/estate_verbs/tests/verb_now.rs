// codechi:test rit
use super::support::*;
use crate::node_store::NodeStore;
use persistence_kit::types::TypedValue;
use std::collections::HashMap;

#[test]
fn reanchor_uses_caller_now() {
    let estate = make_estate();
    let drawer = basic_capture(&estate, "reanchor target", "original");
    let before = estate.audit_trail(&drawer.id).unwrap().len();

    estate.reanchor_at(&drawer.id, Some("new room"), None, None, 4_102_444_800_000).unwrap();

    let events = estate.audit_trail(&drawer.id).unwrap();
    assert_eq!(events.len(), before + 1);
    assert_eq!(events.last().unwrap().hlc.physical_time, 4_102_444_800_000);
    let moved = estate.store.get_drawer(&drawer.id).unwrap().unwrap();
    let nodes = NodeStore::new(estate.store.storage().unwrap(), None);
    let mut room = nodes.get_node(Uuid::parse_str(&moved.parent_node_id).unwrap()).unwrap().unwrap();
    if room.depth == 3 {
        room = nodes.get_node(room.parent_id.unwrap()).unwrap().unwrap();
    }
    assert_eq!(room.display_name, "new room");
    assert_eq!(room.created_at, 4_102_444_800_000);
}

#[test]
fn mutate_uses_caller_now() {
    let cases = [
        ("Confirm", MutationKind::Confirm),
        ("Reject", MutationKind::Reject),
        ("Contest", MutationKind::Contest),
        ("Resolve", MutationKind::Resolve),
        ("Accept", MutationKind::Accept),
        ("Supersede", MutationKind::Supersede),
        ("Revive", MutationKind::Revive),
        ("CorrectSensitivity", MutationKind::CorrectSensitivity(AdjectiveSensitivity::Elevated)),
        ("CorrectTrust", MutationKind::CorrectTrust(Trust::Canonical)),
        ("CorrectExportability", MutationKind::CorrectExportability(AdjectiveExportability::Public)),
        ("SetSubject", MutationKind::SetSubject("a subject".to_string())),
    ];
    let mut failed = Vec::new();
    for (name, kind) in cases {
        let result = std::panic::catch_unwind(|| {
            let estate = make_estate();
            let drawer = basic_capture(&estate, "mutation target", "study");
            match name {
                "Reject" | "Resolve" => estate.mutate_at(&drawer.id, MutationKind::Contest, None, MUTATE_NOW).unwrap(),
                "Accept" => estate.mutate_at(&drawer.id, MutationKind::CorrectTrust(Trust::Canonical), None, MUTATE_NOW).unwrap(),
                "Revive" => estate.withdraw(&drawer.id, None, 1_700_000_002_000).unwrap(),
                _ => (),
            }
            let before = estate.audit_trail(&drawer.id).unwrap().len();
            estate.mutate_at(&drawer.id, kind, None, 4_102_444_800_000).unwrap();
            let events = estate.audit_trail(&drawer.id).unwrap();
            assert_eq!(events.len(), before + 1, "{name}: one new audit event");
            assert_eq!(events.last().unwrap().hlc.physical_time, 4_102_444_800_000, "{name}");
        });
        if result.is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed mutation cases: {failed:?}");
}

#[test]
fn withdraw_uses_caller_now() {
    let estate = make_estate();
    let drawer = basic_capture(&estate, "withdraw target", "study");
    let before = estate.audit_trail(&drawer.id).unwrap().len();

    estate.withdraw(&drawer.id, None, 4_102_444_800_000).unwrap();

    let events = estate.audit_trail(&drawer.id).unwrap();
    assert_eq!(events.len(), before + 1);
    assert_eq!(events.last().unwrap().hlc.physical_time, 4_102_444_800_000);
}

#[test]
fn capture_dataset_handle_uses_caller_now() {
    let estate = make_estate();
    let drawer = estate.capture_dataset_handle(
        Uuid::new_v4(), vec![], 0, "source", Some("dataset wing"), "dataset room",
        "alice", 0, "5", 4_102_444_800_000,
    ).unwrap();

    let stored = estate.store.get_drawer(&drawer.id).unwrap().unwrap();
    assert_eq!(stored.filed_at, 4_102_444_800_000);
    assert_eq!(stored.event_time, 4_102_444_800_000);
    let nodes = NodeStore::new(estate.store.storage().unwrap(), None);
    let room = nodes.get_node(Uuid::parse_str(&stored.parent_node_id).unwrap()).unwrap().unwrap();
    let wing = nodes.get_node(room.parent_id.unwrap()).unwrap().unwrap();
    assert_eq!(room.display_name, "dataset room");
    assert_eq!(room.created_at, 4_102_444_800_000);
    assert_eq!(wing.display_name, "dataset wing");
    assert_eq!(wing.created_at, 4_102_444_800_000);
}

#[test]
fn reanchor_anchor_uses_caller_now() {
    let estate = make_estate();
    let drawer = basic_capture(&estate, "anchor target", "original");
    let before = estate.audit_trail(&drawer.id).unwrap().len();

    estate.reanchor_anchor_at(&drawer.id, LatticeAnchor::udc("700"), "human", "manual correction", 4_102_444_800_000).unwrap();

    let events = estate.audit_trail(&drawer.id).unwrap();
    assert_eq!(events.len(), before + 1);
    assert_eq!(events.last().unwrap().hlc.physical_time, 4_102_444_800_000);
    assert_eq!(estate.store.get_drawer(&drawer.id).unwrap().unwrap().udc_code, "700");
}

#[test]
fn patch_dataset_handle_signatures_uses_caller_now() {
    let estate = make_estate();
    let drawer = estate.capture_dataset_handle(
        Uuid::new_v4(), vec![], 0, "source", Some("dataset wing"), "dataset room",
        "alice", 0, "5", 1_700_000_001_000,
    ).unwrap();
    assert!(estate.store.get_container_fingerprint("dataset wing", "dataset room").unwrap().is_some());

    estate.patch_dataset_handle_signatures_at(&drawer.id, "abc", HashMap::new(), 4_102_444_800_000).unwrap();

    let storage = estate.store.storage().unwrap();
    let rows = storage.row_store().query("container_fingerprints", None, &[], None, None).unwrap();
    let room = rows.iter().find(|row| {
        row.get("wing") == Some(&TypedValue::Text("dataset wing".to_string()))
            && row.get("room") == Some(&TypedValue::Text("dataset room".to_string()))
    }).unwrap();
    assert_eq!(room.get("updatedAt"), Some(&TypedValue::Timestamp(4_102_444_800_000)));
}
