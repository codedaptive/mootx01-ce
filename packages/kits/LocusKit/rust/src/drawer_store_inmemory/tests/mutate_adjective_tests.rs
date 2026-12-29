// codechi:test zit
//! `mutate_adjective`: the audit row and the persisted value, and the forbidden-combination refusal.
use super::*;

#[test]
fn mutate_adjective_writes_audit_and_persists() {
    let store = open_store();
    let d = sample_drawer("11111111-1111-4111-8111-111111111111", "w", "k", "hi");
    store.add_drawer(&d, NOW).unwrap();
    // Trust at bits 18-23 (cookbook §2.3); canonical = raw 3.
    let trust_canonical = Trust::Canonical.raw_value() << 18;
    store
        .mutate_adjective(
            "11111111-1111-4111-8111-111111111111",
            trust_canonical,
            "alice",
            Some("uplift"),
            NOW + 1,
        )
        .unwrap();
    assert_eq!(
        store
            .get_drawer("11111111-1111-4111-8111-111111111111")
            .unwrap()
            .unwrap()
            .adjective_bitmap,
        trust_canonical
    );
    // One audit event whose after-adjective carries the trust write
    // (the gate appended it; bitmap_audit is retired for this path).
    let row = Uuid::parse_str("11111111-1111-4111-8111-111111111111").unwrap();
    let events = store.storage().audit_log().events_for_row(row).unwrap();
    assert_eq!(events.len(), 2); // capture (genesis) + the adjective mutation
    assert_eq!(events[0].verb, "capture");
    assert_eq!(
        (events[1].after_adjective >> 18) & 0x3F,
        Trust::Canonical.raw_value()
    );
}

#[test]
fn mutate_adjective_rejects_forbidden_combo() {
    let store = open_store();
    let d = sample_drawer("11111111-1111-4111-8111-111111111111", "w", "k", "hi");
    store.add_drawer(&d, NOW).unwrap();
    let bad = (AdjectiveSensitivity::Secret.raw_value() << 6)
        | (AdjectiveExportability::Public.raw_value() << 12);
    let err = store
        .mutate_adjective(
            "11111111-1111-4111-8111-111111111111",
            bad,
            "alice",
            None,
            NOW + 1,
        )
        .unwrap_err();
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
    // Drawer unchanged; the rejected mutation appended NO new event,
    // but the genesis capture event remains (it is the only event).
    assert_eq!(
        store
            .get_drawer("11111111-1111-4111-8111-111111111111")
            .unwrap()
            .unwrap()
            .adjective_bitmap,
        0
    );
    let row = Uuid::parse_str("11111111-1111-4111-8111-111111111111").unwrap();
    let events = store.storage().audit_log().events_for_row(row).unwrap();
    assert_eq!(
        events.len(),
        1,
        "only the genesis capture event; the rejected mutation appended nothing"
    );
    assert_eq!(events[0].verb, "capture");
}
