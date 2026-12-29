// codechi:test rit
use std::{collections::BTreeMap, fs};

use crate::scratch::ScratchDir;

use aria_mcp::{
    estate_registry::{EstateRegistry, OpenEstate},
};
use serving_lib::JsonValue;
use persistence_kit::types::TypedValue;

use super::support::{cell, file_dataset, stored_rows_by_key};

/// Writes `csv` into a scratch folder under the home directory, the import root
/// that `resolve_csv_path` accepts, files it and returns the stored rows. The
/// folder is removed when this returns.
fn file_csv_rows(
    open: &OpenEstate,
    csv: &str,
    columns: Option<&[JsonValue]>,
) -> BTreeMap<String, BTreeMap<String, TypedValue>> {
    let root = std::env::home_dir().expect("the platform home directory defines the dataset import root");
    fs::create_dir_all(&root).expect("authorized test scratch root");
    let folder = ScratchDir::new_in(&root, "aria-v2-csv-numeric");
    let file = folder.join("import.csv");
    fs::write(&file, csv).expect("CSV fixture must write");
    let path = file.to_str().expect("UTF-8 fixture path");
    let dataset_id = file_dataset(open, "csv-numeric", columns, None, Some(path));
    stored_rows_by_key(open, dataset_id)
}

#[test]
fn csv_numeric_inference_requires_finite_values() {
    let csv = [
        "key,mixed,mixed_inf,finite_float,finite_big,ints,int_with_empty,nonfinite_only",
        "r1,1.5,2.5,1.5,1e308,9223372036854775807,7,NaN",
        "r2,nan,inf,,-1e308,-9223372036854775808,,-inf",
        "r3,,,-2.25,,,,",
    ]
    .join("\n");
    let registry = EstateRegistry::new_inmemory_bare();
    let stored = file_csv_rows(&registry.default, &csv, None);

    // A column with any nonfinite or non-numeric sample is TEXT as a whole, so its
    // finite cells keep their text too. Empty cells stay null.
    let expected: Vec<(&str, &str, TypedValue)> = vec![
        ("r1", "mixed", TypedValue::Text("1.5".into())),
        ("r2", "mixed", TypedValue::Text("nan".into())),
        ("r3", "mixed", TypedValue::Null),
        ("r1", "mixed_inf", TypedValue::Text("2.5".into())),
        ("r2", "mixed_inf", TypedValue::Text("inf".into())),
        ("r3", "mixed_inf", TypedValue::Null),
        ("r1", "finite_float", TypedValue::Float(1.5)),
        ("r2", "finite_float", TypedValue::Null),
        ("r3", "finite_float", TypedValue::Float(-2.25)),
        ("r1", "finite_big", TypedValue::Float(1e308)),
        ("r2", "finite_big", TypedValue::Float(-1e308)),
        ("r3", "finite_big", TypedValue::Null),
        ("r1", "ints", TypedValue::Int(i64::MAX)),
        ("r2", "ints", TypedValue::Int(i64::MIN)),
        ("r3", "ints", TypedValue::Null),
        ("r1", "int_with_empty", TypedValue::Int(7)),
        ("r2", "int_with_empty", TypedValue::Null),
        ("r1", "nonfinite_only", TypedValue::Text("NaN".into())),
        ("r2", "nonfinite_only", TypedValue::Text("-inf".into())),
        ("r3", "nonfinite_only", TypedValue::Null),
    ];
    for (key, column, value) in expected {
        assert_eq!(cell(&stored, key, column), value, "CSV inference, {key}.{column}");
    }
}

#[test]
fn csv_float_hints_retain_nonfinite_text() {
    let csv = [
        "key,f,g",
        "r1,1.5,9223372036854775807",
        "r2,nan,-9223372036854775808",
        "r3,,",
        "r4,inf,1e308",
        "r5,-1e309,0x1p1024",
    ]
    .join("\n");
    let columns = [
        JsonValue::try_from(serde_json::json!({"name": "f", "type": "float"})).unwrap(),
        JsonValue::try_from(serde_json::json!({"name": "g", "type": "float"})).unwrap(),
    ];
    let registry = EstateRegistry::new_inmemory_bare();
    let stored = file_csv_rows(&registry.default, &csv, Some(columns.as_slice()));

    let expected: Vec<(&str, &str, TypedValue)> = vec![
        ("r1", "f", TypedValue::Float(1.5)),
        ("r1", "g", TypedValue::Float(9_223_372_036_854_775_808.0)),
        ("r2", "f", TypedValue::Text("nan".into())),
        ("r2", "g", TypedValue::Float(-9_223_372_036_854_775_808.0)),
        ("r3", "f", TypedValue::Null),
        ("r3", "g", TypedValue::Null),
        ("r4", "f", TypedValue::Text("inf".into())),
        ("r4", "g", TypedValue::Float(1e308)),
        ("r5", "f", TypedValue::Text("-1e309".into())),
        ("r5", "g", TypedValue::Text("0x1p1024".into())),
    ];
    for (key, column, value) in expected {
        assert_eq!(cell(&stored, key, column), value, "CSV FLOAT hint, {key}.{column}");
    }
}
