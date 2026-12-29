// codechi:test rit
use std::collections::BTreeMap;
use persistence_kit::TypedValue;
use substrate_types::hlc::HLC;
use convergence_kit::{ColumnHLCMap, PackedHLC, SyncEventKind, SyncRecord, SyncValueMap};
use uuid::Uuid;

#[test]
fn sync_record_serde_json_roundtrips() {
    let mut values = BTreeMap::new();
    values.insert("id".to_string(), TypedValue::Uuid(Uuid::new_v4()));
    values.insert("content".to_string(), TypedValue::Text("body".into()));
    let record = SyncRecord::new(
        "drawers",
        SyncEventKind::Insert,
        Uuid::new_v4(),
        Some(SyncValueMap::from_typed(values)),
        HLC { physical_time: 100, logical_count: 0, node_id: 1 },
        1,
        "test-kit",
    );
    let bytes = serde_json::to_vec(&record).expect("encode");
    let back: SyncRecord = serde_json::from_slice(&bytes).expect("decode");
    assert_eq!(back.table, "drawers");
    assert_eq!(back.kit_id, "test-kit");
    assert_eq!(back.schema_version, 1);
    assert_eq!(back.event, SyncEventKind::Insert);
    assert_eq!(back.hlc.physical_time, 100);
}

/// SyncRecord with columnHLCs round-trips through serde_json.
#[test]
fn sync_record_with_column_hlcs_roundtrips() {
    use substrate_types::hlc::HLC;
    let mut col_map = ColumnHLCMap::new();
    let ch: PackedHLC = HLC { physical_time: 500_000, logical_count: 1, node_id: 3 }.into();
    col_map.entries.insert("name".to_string(), ch);

    let mut record = SyncRecord::new(
        "items",
        SyncEventKind::Insert,
        Uuid::new_v4(),
        None,
        HLC { physical_time: 1_000_000, logical_count: 0, node_id: 1 },
        1,
        "TestKit",
    );
    record.column_hlcs = Some(col_map.clone());

    let bytes = serde_json::to_vec(&record).expect("encode");
    let back: SyncRecord = serde_json::from_slice(&bytes).expect("decode");
    assert_eq!(back.column_hlcs, Some(col_map));
}

/// SyncRecord without columnHLCs omits the field from JSON (backward compat).
#[test]
fn sync_record_without_column_hlcs_omits_field() {
    let record = SyncRecord::new(
        "items",
        SyncEventKind::Insert,
        Uuid::new_v4(),
        None,
        substrate_types::hlc::HLC { physical_time: 1_000, logical_count: 0, node_id: 1 },
        1,
        "TestKit",
    );
    // column_hlcs is None by default
    assert!(record.column_hlcs.is_none());

    let json = serde_json::to_string(&record).expect("encode");
    assert!(
        !json.contains("column_hlcs") && !json.contains("columnHLCs"),
        "nil columnHLCs must be omitted from JSON, got: {}",
        json
    );
}
