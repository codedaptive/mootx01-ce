// codechi:test rit
use aria_mcp::estate_registry::EstateRegistry;
use serving_lib::JsonValue;
use persistence_kit::types::TypedValue;

use super::support::{cell, file_dataset, stored_rows_by_key};

#[test]
fn int_hint_double_conversion_stays_exact_at_int64_bounds() {
    let two_to_63 = 9_223_372_036_854_775_808.0_f64;
    let below_two_to_63 = f64::from_bits(two_to_63.to_bits() - 1);
    let above_two_to_63 = f64::from_bits(two_to_63.to_bits() + 1);
    let below_minus_two_to_63 = f64::from_bits((-two_to_63).to_bits() + 1);
    let above_minus_two_to_63 = f64::from_bits((-two_to_63).to_bits() - 1);
    let vectors: [(&str, f64, TypedValue); 10] = [
        ("min-exact", -two_to_63, TypedValue::Int(i64::MIN)),
        ("min-below", below_minus_two_to_63, TypedValue::Float(below_minus_two_to_63)),
        ("min-above", above_minus_two_to_63, TypedValue::Int(-9_223_372_036_854_774_784)),
        ("max-exact", two_to_63, TypedValue::Float(two_to_63)),
        ("max-below", below_two_to_63, TypedValue::Int(9_223_372_036_854_774_784)),
        ("max-above", above_two_to_63, TypedValue::Float(above_two_to_63)),
        ("fraction", 1.5, TypedValue::Float(1.5)),
        ("whole", 3.0, TypedValue::Int(3)),
        ("high-out-of-range", 1e19, TypedValue::Float(1e19)),
        ("low-out-of-range", -1e19, TypedValue::Float(-1e19)),
    ];
    let columns = [
        JsonValue::try_from(serde_json::json!({"name": "key", "type": "text"})).unwrap(),
        JsonValue::try_from(serde_json::json!({"name": "n", "type": "int"})).unwrap(),
    ];
    let rows: Vec<JsonValue> = vectors
        .iter()
        .map(|(key, value, _)| JsonValue::try_from(serde_json::json!({"key": key, "n": value})).unwrap())
        .collect();
    let registry = EstateRegistry::new_inmemory_bare();
    let dataset_id = file_dataset(
        &registry.default, "int-hint-bounds",
        Some(columns.as_slice()), Some(rows.as_slice()), None,
    );
    let stored = stored_rows_by_key(&registry.default, dataset_id);

    for (key, value, expected) in &vectors {
        assert_eq!(cell(&stored, key, "n"), *expected, "INT hint, {key}: native double {value}");
    }
}
