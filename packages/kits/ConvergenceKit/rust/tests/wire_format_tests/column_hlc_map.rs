// codechi:test rit
use convergence_kit::{ColumnHLCMap, PackedHLC};

// ── ColumnHLCMap wire-format tests (B-8 / C-8 cross-port parity) ─────────

/// ColumnHLCMap round-trips through serde_json without data loss.
/// Verifies entries key is present and PackedHLC fields use camelCase.
#[test]
fn column_hlc_map_serde_json_roundtrips() {
    use substrate_types::hlc::HLC;
    let mut map = ColumnHLCMap::new();
    let h1: PackedHLC = HLC { physical_time: 1_000_000, logical_count: 5, node_id: 2 }.into();
    let h2: PackedHLC = HLC { physical_time: 2_000_000, logical_count: 0, node_id: 1 }.into();
    map.entries.insert("title".to_string(), h1);
    map.entries.insert("body".to_string(), h2);

    let bytes = serde_json::to_vec(&map).expect("encode");
    let back: ColumnHLCMap = serde_json::from_slice(&bytes).expect("decode");
    assert_eq!(back, map);
    assert_eq!(back.entries["title"].physical_time, 1_000_000);
    assert_eq!(back.entries["title"].logical_count, 5);
    assert_eq!(back.entries["title"].node_id, 2);
}

/// JSON shape has top-level "entries" key matching the Swift encoding.
#[test]
fn column_hlc_map_json_has_entries_key() {
    use substrate_types::hlc::HLC;
    let mut map = ColumnHLCMap::new();
    let h: PackedHLC = HLC { physical_time: 100, logical_count: 0, node_id: 1 }.into();
    map.entries.insert("col".to_string(), h);

    let json = serde_json::to_string(&map).expect("encode");
    assert!(
        json.starts_with("{\"entries\":"),
        "ColumnHLCMap JSON must start with {{\"entries\":, got: {}",
        json
    );
}

/// PackedHLC within entries uses camelCase field names (physicalTime, logicalCount, nodeID).
/// Matches Swift JSONEncoder output for cross-port parity (C-8).
#[test]
fn column_hlc_map_hlc_uses_camel_case_keys() {
    use substrate_types::hlc::HLC;
    let mut map = ColumnHLCMap::new();
    let h: PackedHLC = HLC { physical_time: 42, logical_count: 1, node_id: 7 }.into();
    map.entries.insert("score".to_string(), h);

    let json = serde_json::to_string(&map).expect("encode");
    // Must contain camelCase keys
    assert!(json.contains("physicalTime"), "must contain 'physicalTime', got: {}", json);
    assert!(json.contains("logicalCount"), "must contain 'logicalCount', got: {}", json);
    assert!(json.contains("nodeID"), "must contain 'nodeID', got: {}", json);
    // Must NOT contain snake_case
    assert!(!json.contains("physical_time"), "must not contain 'physical_time', got: {}", json);
    assert!(!json.contains("node_id"), "must not contain 'node_id', got: {}", json);
}

/// Decodes the golden JSON produced by Swift's JSONEncoder for ColumnHLCMap.
/// This verifies the cross-port wire contract (C-8).
#[test]
fn column_hlc_map_decodes_swift_golden_json() {
    // Exact output of Swift's JSONEncoder on ColumnHLCMap with one entry
    // "title" → PackedHLC(physicalTime: 1000000, logicalCount: 5, nodeID: 2)
    let golden = r#"{"entries":{"title":{"physicalTime":1000000,"logicalCount":5,"nodeID":2}}}"#;
    let map: ColumnHLCMap = serde_json::from_str(golden).expect("decode Swift golden JSON");
    let entry = map.entries.get("title").expect("title entry missing");
    assert_eq!(entry.physical_time, 1_000_000);
    assert_eq!(entry.logical_count, 5);
    assert_eq!(entry.node_id, 2);
}

/// ColumnHLCMap.merge picks the highest HLC per column (commutative).
#[test]
fn column_hlc_map_merge_picks_highest_per_column() {
    use substrate_types::hlc::HLC;
    let lo: PackedHLC = HLC { physical_time: 100, logical_count: 0, node_id: 1 }.into();
    let hi: PackedHLC = HLC { physical_time: 200, logical_count: 0, node_id: 1 }.into();

    let mut a = ColumnHLCMap::new();
    a.entries.insert("c1".to_string(), hi);
    a.entries.insert("c2".to_string(), lo);

    let mut b = ColumnHLCMap::new();
    b.entries.insert("c1".to_string(), lo);
    b.entries.insert("c3".to_string(), hi);

    let ab = a.merge(&b);
    let ba = b.merge(&a);

    // Commutativity: a.merge(b) == b.merge(a)
    assert_eq!(ab, ba);
    // c1: hi wins
    assert_eq!(ab.entries["c1"].physical_time, 200);
    // c2: only in a
    assert_eq!(ab.entries["c2"].physical_time, 100);
    // c3: only in b
    assert_eq!(ab.entries["c3"].physical_time, 200);
}
