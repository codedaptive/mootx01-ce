// codechi:test rit
use substrate_types::fingerprint256::Fingerprint256;
use substrate_types::hlc::HLC;
use convergence_kit::{ConflictPolicy, FingerprintWire, PackedHLC, SyncEventKind};

#[test]
fn packed_hlc_roundtrips() {
    let h = HLC { physical_time: 9_999, logical_count: 3, node_id: 1 };
    let p: PackedHLC = h.into();
    assert_eq!(p.physical_time, 9_999);
    let back: HLC = p.into();
    assert_eq!(back, h);
}

#[test]
fn fingerprint_wire_roundtrips() {
    let fp = Fingerprint256::new(1, 2, 3, 4);
    let w: FingerprintWire = fp.into();
    assert_eq!(w.block0, 1);
    let back: Fingerprint256 = w.into();
    assert_eq!(back, fp);
}

#[test]
fn storage_event_to_sync_event_kind_bidirectional() {
    use persistence_kit::StorageEvent;
    assert_eq!(SyncEventKind::from(StorageEvent::Insert), SyncEventKind::Insert);
    assert_eq!(SyncEventKind::from(StorageEvent::Update), SyncEventKind::Update);
    assert_eq!(SyncEventKind::from(StorageEvent::Delete), SyncEventKind::Delete);
    let back: StorageEvent = SyncEventKind::Insert.into();
    assert!(matches!(back, StorageEvent::Insert));
}

/// ConflictPolicy::FieldLevelLWW serialises as "fieldLevelLWW" (camelCase via
/// serde rename_all = "camelCase"). Must match Swift's raw-string encoding.
#[test]
fn conflict_policy_field_level_lww_encodes_camel_case() {
    let policy = ConflictPolicy::FieldLevelLWW;
    let json = serde_json::to_string(&policy).expect("encode");
    assert_eq!(json, "\"fieldLevelLWW\"",
               "ConflictPolicy::FieldLevelLWW must encode as 'fieldLevelLWW'");
}

/// ConflictPolicy::FieldLevelLWW decodes from "fieldLevelLWW" (Swift golden).
#[test]
fn conflict_policy_field_level_lww_decodes_from_camel_case() {
    let policy: ConflictPolicy = serde_json::from_str("\"fieldLevelLWW\"").expect("decode");
    assert_eq!(policy, ConflictPolicy::FieldLevelLWW);
}
