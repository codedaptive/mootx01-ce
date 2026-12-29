// codechi:test rit
use std::collections::BTreeMap;

use convergence_kit::{ColumnHLCMap, PackedHLC, SyncEventKind, SyncRecord, SyncValueMap};
use persistence_kit::{TypedValue, deterministic_row_key};
use substrate_types::hlc::HLC;
use uuid::Uuid;

fn values(id: &str, title: &str, body: &str) -> BTreeMap<String, TypedValue> {
    BTreeMap::from([("id".into(), TypedValue::Text(id.into())),
        ("title".into(), TypedValue::Text(title.into())),
        ("body".into(), TypedValue::Text(body.into())),
        ("sealed".into(), TypedValue::Blob(vec![0, 255, 7])),
        ("score".into(), TypedValue::Int(42))])
}
fn record(id: &str, title: &str, body: &str, time: i64, cols: Option<&[(&str, i64)]>) -> SyncRecord {
    let mut result = SyncRecord::new("items", SyncEventKind::Update, deterministic_row_key(id),
        Some(SyncValueMap::from_typed(values(id, title, body))), HLC::new(time, 0, 1), 1, "test-kit");
    result.column_hlcs = cols.map(|cols| ColumnHLCMap { entries: cols.iter().map(|(k, t)|
        (k.to_string(), PackedHLC::from(HLC::new(*t, 0, 1)))).collect() });
    result
}

#[test]
fn malformed_column_hlc_map_is_refused_not_omitted() {
    let mut json = serde_json::to_value(record(&Uuid::new_v4().to_string(), "x", "y", 1, None)).unwrap();
    json["columnHlcs"] = serde_json::json!({"entries": 7});
    assert!(serde_json::from_value::<SyncRecord>(json).is_err());
}
