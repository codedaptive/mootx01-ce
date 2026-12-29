// codechi:test zit
use convergence_kit::{PackedHLC, SyncValueBox};

// ── SyncValueBox ───────────────────────────────────────────────

#[test]
fn sync_value_box_text_encodes_adjacently_tagged() {
    let v = SyncValueBox::Text("hello".to_string());
    let json = serde_json::to_string(&v).unwrap();
    assert_eq!(json, r#"{"kind":"text","payload":"hello"}"#);
}

#[test]
fn sync_value_box_null_encodes_without_payload() {
    let v = SyncValueBox::Null;
    let json = serde_json::to_string(&v).unwrap();
    assert_eq!(json, r#"{"kind":"null"}"#);
}

#[test]
fn sync_value_box_int_encodes_adjacently_tagged() {
    let v = SyncValueBox::Int(42);
    let json = serde_json::to_string(&v).unwrap();
    assert_eq!(json, r#"{"kind":"int","payload":42}"#);
}

#[test]
fn sync_value_box_timestamp_encodes_as_epoch_seconds() {
    let v = SyncValueBox::Timestamp(1_700_000_000);
    let json = serde_json::to_string(&v).unwrap();
    assert_eq!(json, r#"{"kind":"timestamp","payload":1700000000}"#);
}

#[test]
fn sync_value_box_blob_encodes_as_byte_array() {
    let v = SyncValueBox::Blob(vec![0xCA, 0xFE]);
    let json = serde_json::to_string(&v).unwrap();
    assert_eq!(json, r#"{"kind":"blob","payload":[202,254]}"#);
}

#[test]
fn sync_value_box_hlc_encodes_nested_packed_hlc() {
    let v = SyncValueBox::Hlc(PackedHLC {
        physical_time: 500,
        logical_count: 1,
        node_id: 2,
    });
    let json = serde_json::to_string(&v).unwrap();
    assert!(json.contains("\"kind\":\"hlc\""));
    assert!(json.contains("\"physicalTime\":500"));
    assert!(json.contains("\"nodeID\":2"));
}

#[test]
fn sync_value_box_decodes_swift_golden_array() {
    let golden = r#"[{"kind":"text","payload":"hello"},{"kind":"int","payload":42},{"kind":"null"},{"kind":"bool","payload":true},{"kind":"bitmap","payload":255},{"kind":"float","payload":3.14},{"kind":"timestamp","payload":1700000000}]"#;
    let boxes: Vec<SyncValueBox> = serde_json::from_str(golden).unwrap();
    assert_eq!(boxes.len(), 7);
    assert!(matches!(&boxes[0], SyncValueBox::Text(s) if s == "hello"));
    assert!(matches!(&boxes[1], SyncValueBox::Int(42)));
    assert!(matches!(&boxes[2], SyncValueBox::Null));
    assert!(matches!(&boxes[3], SyncValueBox::Bool(true)));
    assert!(matches!(&boxes[4], SyncValueBox::Bitmap(255)));
    assert!(matches!(&boxes[6], SyncValueBox::Timestamp(1_700_000_000)));
}
