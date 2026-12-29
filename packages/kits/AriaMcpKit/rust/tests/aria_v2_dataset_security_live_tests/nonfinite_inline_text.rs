// codechi:test rit
use aria_mcp::estate_registry::EstateRegistry;
use serving_lib::JsonValue;
use persistence_kit::types::TypedValue;

use super::support::{cell, file_dataset, stored_rows_by_key};

/// Numeric conversion (S-265). Ingestion twins read typed values from the store,
/// so a nonfinite float is observed as its variant, never as the JSON null it
/// renders. Mirrors Tests/AriaMCPTests/DatasetToolsTests+NumericConversion.swift.
///
/// Selected spellings Rust's f64 parser may accept as nonfinite (casings and overflow
/// included), plus a hex float. Acceptance is recorded by the diagnostic in the test,
/// not assumed; every spelling here stays its original text whichever way it parses.
const NONFINITE_SPELLINGS: [&str; 17] = [
    "NaN", "nan", "NAN", "+nan", "-nan",
    "inf", "INF", "+inf", "-inf",
    "infinity", "Infinity", "+Infinity", "-Infinity",
    "1e309", "-1e309", "1e400", "0x1p1024",
];

/// One inline row for the nonfinite-text vector. `None` leaves that key absent.
struct NumericVector {
    key: String,
    f: Option<serde_json::Value>,
    u: Option<serde_json::Value>,
    expected_f: TypedValue,
    expected_u: TypedValue,
}

/// A row whose FLOAT-hinted `f` and unhinted `u` cells both hold `text`.
fn numeric_vector(key: &str, text: &str, expected_f: TypedValue, expected_u: TypedValue) -> NumericVector {
    NumericVector {
        key: key.to_owned(),
        f: Some(serde_json::json!(text)),
        u: Some(serde_json::json!(text)),
        expected_f,
        expected_u,
    }
}

#[test]
fn numeric_strings_retain_nonfinite_text() {
    // Records which spellings Rust's f64 parser accepts, before any dataset is filed,
    // so the first run shows the accepted set (including the hex float rejection).
    for spelling in NONFINITE_SPELLINGS {
        eprintln!("f64 parse of {spelling:?}: {:?}", spelling.parse::<f64>());
    }
    let registry = EstateRegistry::new_inmemory_bare();
    let columns = [
        JsonValue::try_from(serde_json::json!({"name": "key", "type": "text"})).unwrap(),
        JsonValue::try_from(serde_json::json!({"name": "f", "type": "float"})).unwrap(),
        JsonValue::try_from(serde_json::json!({"name": "u"})).unwrap(),
    ];
    let mut vectors: Vec<NumericVector> = NONFINITE_SPELLINGS
        .iter()
        .map(|&spelling| numeric_vector(
            spelling, spelling,
            TypedValue::Text(spelling.to_owned()), TypedValue::Text(spelling.to_owned()),
        ))
        .collect();
    vectors.extend([
        numeric_vector("1.5", "1.5", TypedValue::Float(1.5), TypedValue::Float(1.5)),
        numeric_vector("1e308", "1e308", TypedValue::Float(1e308), TypedValue::Float(1e308)),
        numeric_vector("-1e308", "-1e308", TypedValue::Float(-1e308), TypedValue::Float(-1e308)),
        numeric_vector("42", "42", TypedValue::Float(42.0), TypedValue::Int(42)),
        numeric_vector(
            "9223372036854775807", "9223372036854775807",
            TypedValue::Float(9_223_372_036_854_775_808.0), TypedValue::Int(i64::MAX),
        ),
        numeric_vector(
            "-9223372036854775808", "-9223372036854775808",
            TypedValue::Float(-9_223_372_036_854_775_808.0), TypedValue::Int(i64::MIN),
        ),
        NumericVector {
            key: "explicit-null".to_owned(),
            f: Some(serde_json::Value::Null),
            u: Some(serde_json::Value::Null),
            expected_f: TypedValue::Null,
            expected_u: TypedValue::Null,
        },
        NumericVector {
            key: "missing".to_owned(),
            f: None,
            u: None,
            expected_f: TypedValue::Null,
            expected_u: TypedValue::Null,
        },
        NumericVector {
            key: "empty".to_owned(),
            f: Some(serde_json::json!("")),
            u: None,
            expected_f: TypedValue::Null,
            expected_u: TypedValue::Null,
        },
    ]);

    let rows: Vec<JsonValue> = vectors
        .iter()
        .map(|vector| {
            let mut object = serde_json::Map::new();
            object.insert("key".to_owned(), serde_json::json!(vector.key));
            if let Some(f) = &vector.f {
                object.insert("f".to_owned(), f.clone());
            }
            if let Some(u) = &vector.u {
                object.insert("u".to_owned(), u.clone());
            }
            JsonValue::try_from(serde_json::Value::Object(object)).unwrap()
        })
        .collect();
    let dataset_id = file_dataset(
        &registry.default, "nonfinite-text",
        Some(columns.as_slice()), Some(rows.as_slice()), None,
    );
    let stored = stored_rows_by_key(&registry.default, dataset_id);

    for vector in &vectors {
        assert_eq!(cell(&stored, &vector.key, "f"), vector.expected_f,
            "FLOAT hint, key {}", vector.key);
        assert_eq!(cell(&stored, &vector.key, "u"), vector.expected_u,
            "unhinted inference, key {}", vector.key);
    }
}
