// codechi:test rit
use std::collections::BTreeMap;
use persistence_kit::TypedValue;
use convergence_kit::{SyncValueBox, SyncValueMap};

// ── SyncValueBox depth cap ──────────────
//
// SYNC_VALUE_BOX_MAX_ARRAY_DEPTH = 3. A depth-3 array round-trips cleanly;
// a depth-4 array is rejected on both encode and decode (never a crash).

/// Helper: build a SyncValueBox::Array nested `depth` levels deep.
/// The innermost array contains a single Int(42) element.
fn make_nested_array(depth: usize) -> SyncValueBox {
    let mut inner = SyncValueBox::Array(vec![SyncValueBox::Int(42)]);
    for _ in 1..depth {
        inner = SyncValueBox::Array(vec![inner]);
    }
    inner
}

/// Depth-3 array encodes and decodes without error.
/// Verifies the cap allows legitimate usage (LocusKit usage is ≤2, 3 = headroom).
#[test]
fn sync_value_box_array_depth3_roundtrips() {
    let v = make_nested_array(3);
    assert_eq!(v.array_nesting_depth(), 3, "depth should be 3");
    let json = serde_json::to_string(&v).expect("depth-3 encode must succeed");
    let back: SyncValueBox = serde_json::from_str(&json).expect("depth-3 decode must succeed");
    assert_eq!(back.array_nesting_depth(), 3);
}

/// Depth-4 decode is rejected with a descriptive error, not a crash or accept.
#[test]
fn sync_value_box_array_depth4_decode_rejected() {
    // Handcrafted depth-4 JSON: array → array → array → array → Int(42).
    let json = r#"{"kind":"array","payload":[{"kind":"array","payload":[{"kind":"array","payload":[{"kind":"array","payload":[{"kind":"int","payload":42}]}]}]}]}"#;
    let result: Result<SyncValueBox, _> = serde_json::from_str(json);
    assert!(
        result.is_err(),
        "depth-4 decode must return Err, not Ok"
    );
    let err_msg = result.unwrap_err().to_string();
    assert!(
        err_msg.contains("depth") || err_msg.contains("4") || err_msg.contains("maximum"),
        "error message must mention depth or maximum, got: {err_msg}"
    );
}

/// Depth-4 encode is rejected with a descriptive error, not silently shipped.
#[test]
fn sync_value_box_array_depth4_encode_rejected() {
    let v = make_nested_array(4);
    assert_eq!(v.array_nesting_depth(), 4, "depth should be 4");
    let result = serde_json::to_string(&v);
    assert!(
        result.is_err(),
        "depth-4 encode must return Err, not Ok"
    );
}

/// Cross-leg golden: the depth-3 JSON below must decode and re-encode
/// byte-identically. The Swift port uses the same JSON.
#[test]
fn sync_value_box_array_depth3_cross_leg_golden() {
    // Canonical depth-3 golden: array → array → array([int(42)])
    // The Swift port must also round-trip this exact JSON.
    let golden = r#"{"kind":"array","payload":[{"kind":"array","payload":[{"kind":"array","payload":[{"kind":"int","payload":42}]}]}]}"#;
    let decoded: SyncValueBox = serde_json::from_str(golden).expect("depth-3 golden must decode");
    assert_eq!(decoded.array_nesting_depth(), 3);
    // Re-encode and verify it matches the golden (stable round-trip)
    let re_encoded = serde_json::to_string(&decoded).expect("re-encode must succeed");
    assert_eq!(re_encoded, golden, "depth-3 round-trip must be byte-identical");
}

#[test]
fn sync_value_map_roundtrips() {
    let mut m = BTreeMap::new();
    m.insert("name".to_string(), TypedValue::Text("Bob".to_string()));
    m.insert("priority".to_string(), TypedValue::Int(5));
    m.insert("flags".to_string(), TypedValue::Bitmap(0xFF));
    let wire = SyncValueMap::from_typed(m.clone());
    let back = wire.into_typed().expect("in-range map must convert");
    assert_eq!(m, back);
}

// ── timestamp unit at the values map ──
//
// A row's values map is where its timestamps meet the wire. The map's entries hold
// seconds, so an outbound TypedValue::Timestamp in milliseconds is divided by 1000
// truncating toward zero before it is stored or encoded.

#[test]
fn timestamp_unit_map_from_typed_writes_seconds() {
    let mut m = BTreeMap::new();
    m.insert("at".to_string(), TypedValue::Timestamp(1_700_000_000_123));
    let wire = SyncValueMap::from_typed(m);
    assert!(
        matches!(wire.entries.get("at"), Some(SyncValueBox::Timestamp(1_700_000_000))),
        "expected seconds in the box, got {:?}",
        wire.entries.get("at")
    );
    let json = serde_json::to_string(&wire).expect("a map of in-range seconds must encode");
    assert!(
        json.contains(r#""at":{"kind":"timestamp","payload":1700000000}"#),
        "expected the golden seconds payload, got: {json}"
    );
}

#[test]
fn timestamp_unit_map_from_typed_writes_nested_seconds() {
    let mut m = BTreeMap::new();
    m.insert(
        "runs".to_string(),
        TypedValue::Array(vec![TypedValue::Timestamp(-1_000), TypedValue::Timestamp(2_500)]),
    );
    let wire = SyncValueMap::from_typed(m);
    match wire.entries.get("runs") {
        Some(SyncValueBox::Array(items)) => {
            let seconds: Vec<i64> = items
                .iter()
                .map(|item| match item {
                    SyncValueBox::Timestamp(s) => *s,
                    other => panic!("expected a timestamp element, got {other:?}"),
                })
                .collect();
            assert_eq!(seconds, vec![-1, 2], "milliseconds truncate toward zero inside arrays");
        }
        other => panic!("expected an array box, got {other:?}"),
    }
}

#[test]
fn timestamp_unit_map_into_typed_converts_nested_milliseconds() {
    let wire = SyncValueMap {
        entries: BTreeMap::from([
            ("at".to_string(), SyncValueBox::Timestamp(9_007_199_254_740_992)),
            ("runs".to_string(), SyncValueBox::Array(vec![
                SyncValueBox::Timestamp(-1),
                SyncValueBox::Array(vec![SyncValueBox::Timestamp(-9_007_199_254_740_992)]),
            ])),
        ]),
    };
    let typed = wire.into_typed().expect("boundary timestamps in a map must convert");
    assert_eq!(typed["at"], TypedValue::Timestamp(9_007_199_254_740_992_000));
    assert_eq!(typed["runs"], TypedValue::Array(vec![
        TypedValue::Timestamp(-1_000),
        TypedValue::Array(vec![TypedValue::Timestamp(-9_007_199_254_740_992_000)]),
    ]));
}

#[test]
fn timestamp_unit_map_into_typed_refuses_nested_out_of_range() {
    for seconds in [9_007_199_254_740_993, -9_007_199_254_740_993, i64::MAX, i64::MIN] {
        for invalid in [
            SyncValueBox::Timestamp(seconds),
            SyncValueBox::Array(vec![SyncValueBox::Array(vec![SyncValueBox::Timestamp(seconds)])]),
        ] {
            // Refuse the whole map even after converting an earlier valid entry.
            let wire = SyncValueMap { entries: BTreeMap::from([
                ("a_valid".to_string(), SyncValueBox::Timestamp(1)),
                ("z_invalid".to_string(), invalid),
            ]) };
            let err = wire.into_typed().expect_err("an invalid entry must refuse the entire map");
            crate::json_conformance_tests::assert_refused_out_of_range(&err, "nested map");
        }
    }
}
