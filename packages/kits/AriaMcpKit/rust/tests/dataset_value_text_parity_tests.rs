// codechi:test rit
//! Shared Swift-authority value text vectors. S6 is a helper gate, not live rendering.
use aria_mcp::result_composer::{s6_encode_cell, TabularCellValue};
use serde_json::Value;
use std::collections::BTreeSet;

const IDS: &[&str] = &[
    "null", "false", "true", "int", "bitmap", "text", "uuid", "positive_zero",
    "negative_zero", "whole", "negative_whole", "fraction", "small_fixed", "small_exponent",
    "large_fixed", "large_exponent", "smallest_subnormal", "greatest_finite", "nan",
    "positive_infinity", "negative_infinity", "epoch", "pre_epoch", "negative_millisecond",
    "negative_fractional_second", "blob", "json", "hlc", "fingerprint", "array",
    "negative_quiet_nan", "positive_signaling_nan", "negative_signaling_nan",
    "year_9999_last_second", "year_10000", "year_100000", "year_1000000",
];
fn cases() -> Vec<Value> {
    let root: Value = serde_json::from_str(include_str!("../../Tests/Conformance/dataset_value_text_parity.json")).unwrap();
    assert_eq!(root["version"], 1);
    let cases = root["cases"].as_array().expect("cases").clone();
    assert_eq!(cases.len(), IDS.len());
    assert_eq!(cases.iter().map(|c| c["id"].as_str().unwrap()).collect::<BTreeSet<_>>(), IDS.iter().copied().collect());
    for case in &cases {
        assert!(matches!(case["type"].as_str().unwrap(), "null" | "bool" | "int" | "bitmap" | "text" | "uuid" | "float" | "timestamp" | "blob" | "json" | "hlc" | "fingerprint" | "array"), "unknown type: {case}");
    }
    cases
}
#[test]
fn s6_cells_match_fixture() {
    let mut checked = 0;
    let mut failures = Vec::new();
    for case in cases() {
        let value = &case["value"];
        let cell = match case["type"].as_str().unwrap() {
            "bool" => TabularCellValue::Bool(value.as_bool().unwrap()),
            "int" | "bitmap" => TabularCellValue::Integer(value.as_i64().unwrap()),
            "text" => TabularCellValue::Text(value.as_str().unwrap().to_owned()),
            "float" => TabularCellValue::Float(f64::from_bits(u64::from_str_radix(value.as_str().unwrap(), 16).unwrap())),
            _ => { assert!(case.get("expected_s6").is_none(), "opaque S6 case: {case}"); continue; }
        };
        checked += 1;
        let expected = case["expected_s6"].as_str().expect("expected S6 text");
        let actual = s6_encode_cell(&cell);
        if actual.as_bytes() != expected.as_bytes() {
            failures.push(format!("{}: expected {expected:?}, actual {actual:?}", case["id"]));
        }
    }
    assert_eq!(checked, 22);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

use crate::test_support;
use crate::scratch;
use persistence_kit::{types::{TypedValue, ColumnType}, schema::ColumnDeclaration, dataset_store::DatasetSchema};
use std::collections::BTreeMap;
fn typed(case: &Value) -> TypedValue {
    let value = &case["value"];
    match case["type"].as_str().unwrap() {
        "null" => TypedValue::Null,
        "bool" => TypedValue::Bool(value.as_bool().unwrap()),
        "int" => TypedValue::Int(value.as_i64().unwrap()),
        "bitmap" => TypedValue::Bitmap(value.as_i64().unwrap()),
        "text" => TypedValue::Text(value.as_str().unwrap().to_owned()),
        "float" => TypedValue::Float(f64::from_bits(u64::from_str_radix(value.as_str().unwrap(), 16).unwrap())),
        "uuid" => TypedValue::Uuid(value.as_str().unwrap().parse().unwrap()),
        "timestamp" => TypedValue::Timestamp(value.as_i64().unwrap()),
        "blob" => { assert_eq!(value, "010203"); TypedValue::Blob(vec![1,2,3]) },
        "json" => TypedValue::Json(value.as_str().unwrap().as_bytes().to_vec()),
        "hlc" => { assert_eq!(value, "0000000000000000"); TypedValue::Hlc(substrate_types::hlc::HLC::ZERO) },
        "fingerprint" => { assert_eq!(value, &Value::String("0".repeat(64))); TypedValue::Fingerprint(substrate_types::fingerprint256::Fingerprint256::ZERO) },
        "array" => TypedValue::Array(value.as_array().unwrap().iter().map(|v| TypedValue::Text(v.as_str().unwrap().to_owned())).collect()),
        other => panic!("unknown type {other}"),
    }
}
fn data(result: Value) -> Value {
    assert_eq!(result["isError"], false, "{result}");
    // Match Swift's real-wire round trip (whole floats and nonfinite values).
    let wire: Value = serde_json::from_str(&serving_lib::wire_json_to_string(&result)).unwrap();
    wire["structuredContent"]["data"].clone()
}
// Parse real exported CSV; no expected formatter is reimplemented here.
fn csv_records(text: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new(); let mut row = Vec::new(); let mut cell = String::new();
    let mut chars = text.chars().peekable(); let mut quoted = false;
    while let Some(ch) = chars.next() {
        match ch {
            '"' if quoted && chars.peek() == Some(&'"') => { chars.next(); cell.push('"'); },
            '"' => quoted = !quoted,
            ',' if !quoted => row.push(std::mem::take(&mut cell)),
            '\n' if !quoted => { row.push(std::mem::take(&mut cell)); rows.push(std::mem::take(&mut row)); },
            '\r' if !quoted => {},
            _ => cell.push(ch),
        }
    }
    assert!(!quoted);
    if !row.is_empty() || !cell.is_empty() { row.push(cell); rows.push(row); }
    rows
}
#[test]
fn selected_dataset_query_stats_and_vault_csv_match_fixture() {
    use aria_mcp::estate_registry::EstateRegistry;
    use serving_lib::JsonValue;
    let entries = cases();
    let session = test_support::SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    let names: Vec<String> = entries.iter().map(|c| c["id"].as_str().unwrap().to_owned()).collect();
    let schema = DatasetSchema { columns: names.iter().map(|n| ColumnDeclaration::new(n, ColumnType::Text)).collect(), primary_key_column: None };
    let row: BTreeMap<String, TypedValue> = entries.iter().map(|c| (c["id"].as_str().unwrap().to_owned(), typed(c))).collect();
    let dataset_id = uuid::Uuid::new_v4();
    session.coord.lock().unwrap().file_dataset(&session.default.handle, dataset_id, &schema, &[row],
        names.iter().map(|name| locus_kit::dataset_handle::DatasetColumnSummary { name: name.clone(), data_type: "TEXT".to_owned() }).collect(),
        "typed value text fixture", None, "parity", "parity", 0, "000", 1_700_000_000_000).unwrap();
    let args = BTreeMap::from([("dataset_id".to_owned(), JsonValue::try_from(serde_json::json!(dataset_id.to_string())).unwrap())]);
    let query = data(session.call("moot_dataset_query", &args).unwrap());
    assert_eq!(query["rows"].as_array().unwrap().len(), 1);
    let stats = data(session.call("moot_dataset_stats", &args).unwrap());
    let mut failures = Vec::new();
    for entry in &entries {
        let id = entry["id"].as_str().unwrap(); let expected = &entry["expected_json"];
        for (label, actual) in [("query", &query["rows"][0][id]), ("stats min", &stats["stats"][id]["min"]), ("stats max", &stats["stats"][id]["max"])] {
            // JSON value equality does not pin float spelling or the sign of
            // negative zero: an f64 matches by value, so 0.0 and -0.0 are equal
            // here. The CSV and S6 assertions compare each float's exact bytes,
            // so they pin the spelling.
            let equal_float = entry["type"] == "float" && actual.is_number() && expected.is_number()
                && actual.as_f64() == expected.as_f64();
            if actual != expected && !equal_float { failures.push(format!("{label} {id}: expected {expected}, actual {actual}")); }
        }
    }
    let scratch = scratch::ScratchDir::new("dataset-value-text-parity");
    let launch_args = BTreeMap::from([
        ("vaultPath".to_owned(), JsonValue::try_from(serde_json::json!(scratch.path().to_string_lossy())).unwrap()),
        ("scope".to_owned(), JsonValue::try_from(serde_json::json!("believed-including-private")).unwrap()),
    ]);
    let launch = data(session.call("moot_vault_export", &launch_args).expect("vault export; run with MOOTX01_VAULT=1"));
    let job_args = BTreeMap::from([("job_id".to_owned(), JsonValue::try_from(launch["job_id"].clone()).unwrap())]);
    // Rust export records its terminal job status before the dispatch returns.
    let job = data(session.call("moot_vault_job", &job_args).unwrap());
    assert_ne!(job["status"], "failed", "{job}");
    assert_eq!(job["status"], "complete", "export did not complete: {job}");
    fn collect_csv(path: &std::path::Path, files: &mut Vec<std::path::PathBuf>) {
        for entry in std::fs::read_dir(path).unwrap() { let path = entry.unwrap().path();
            if path.is_dir() { collect_csv(&path, files); }
            else if path.extension().and_then(|s| s.to_str()) == Some("csv") { files.push(path); }
        }
    }
    let mut files = Vec::new(); collect_csv(scratch.path(), &mut files); assert_eq!(files.len(), 1);
    let records = csv_records(&std::fs::read_to_string(&files[0]).unwrap());
    assert_eq!(records.len(), 2); assert_eq!(records[0], names); assert_eq!(records[1].len(), entries.len());
    for (entry, actual) in entries.iter().zip(&records[1]) {
        let expected = entry["expected_csv"].as_str().unwrap();
        if actual.as_bytes() != expected.as_bytes() { failures.push(format!("CSV {}: expected {expected:?}, actual {actual:?}", entry["id"])); }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
