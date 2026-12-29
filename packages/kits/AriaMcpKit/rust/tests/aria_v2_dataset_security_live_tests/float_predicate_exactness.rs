// codechi:test rit
use std::collections::BTreeMap;

use crate::scratch::ScratchDir;
use crate::test_support::SelectedV2Session;

use aria_mcp::{
    estate_registry::{EstateOpening, EstateRegistry},
};
use serving_lib::JsonValue;

use super::support::args;

/// Labels the selected query returns for one FLOAT predicate, sorted.
fn matching_labels(
    session: &SelectedV2Session,
    dataset_id: &str,
    op: &str,
    operand: serde_json::Value,
) -> Vec<String> {
    let query = session.call("moot_dataset_query", &args![
        "dataset_id" => dataset_id,
        "where" => serde_json::json!({"col": "v", "op": op, "val": operand}),
        "columns" => serde_json::json!(["label"]),
    ]).expect("selected query must render a receipt");
    assert_eq!(query["isError"], false, "dataset query must succeed: {query}");
    let mut labels: Vec<String> = query["structuredContent"]["data"]["rows"]
        .as_array()
        .expect("query rows")
        .iter()
        .map(|row| row["label"].as_str().expect("row label").to_owned())
        .collect();
    labels.sort();
    labels
}

/// A live FLOAT predicate compares an integer operand exactly, never through Double.
/// Stored values are doubles, so each integer operand is checked against its exact
/// neighbours: a rounded operand (2^53+1 becomes 2^53) changes the row set.
///
/// SQLite, not InMemory: the in-memory comparison would hide the boundary defect.
/// The estate is transient (no federation, no charters), and the configuration
/// seam points at a scratch folder so no production keychain or catalog is read.
#[test]
fn float_predicate_integer_operands_stay_exact() {
    // The config override sets a process fallback read by every registry constructor.
    if crate::reexec::run_in_child() {
        return;
    }
    let scratch = ScratchDir::new("aria-v2-float-predicate");
    genius_locus_kit::EstateCatalog::set_configuration_directory_override(Some(scratch.path().to_path_buf()));
    let path = scratch.join("estate.sqlite").to_string_lossy().into_owned();
    let registry = EstateRegistry::new_sqlite_with(&path, "aria-v2-float-predicate-exact", EstateOpening::TRANSIENT, persistence_kit::EstateEncryptionConfig::plaintext())
        .expect("a transient SQLite estate must open");
    let session = SelectedV2Session::new(registry);

    let filed = session.call("moot_file_dataset", &args![
        "name" => "float-exactness",
        "location" => "tests/dataset",
        "columns" => serde_json::json!([
            {"name": "label", "type": "text"},
            {"name": "v", "type": "float"}
        ]),
        "rows" => serde_json::json!([
            {"label": "minus-2-63", "v": -9_223_372_036_854_775_808.0_f64},
            {"label": "2-53-minus-1", "v": 9_007_199_254_740_991.0_f64},
            {"label": "2-53", "v": 9_007_199_254_740_992.0_f64},
            {"label": "2-53-plus-2", "v": 9_007_199_254_740_994.0_f64},
            {"label": "2-63-below", "v": 9_223_372_036_854_774_784.0_f64},
            {"label": "2-63", "v": 9_223_372_036_854_775_808.0_f64},
            {"label": "2-63-above", "v": 9_223_372_036_854_777_856.0_f64}
        ])
    ]).expect("selected dataset filing must render a receipt");
    assert_eq!(filed["isError"], false, "dataset filing must succeed: {filed}");
    let dataset_id = filed["structuredContent"]["data"]["dataset_id"]
        .as_str()
        .expect("dataset id")
        .to_owned();

    let all = ["2-53", "2-53-minus-1", "2-53-plus-2", "2-63", "2-63-above", "2-63-below", "minus-2-63"];
    let vectors: Vec<(&str, &str, serde_json::Value, Vec<&str>)> = vec![
        // 2^53+1 is not a Double. Rounded, it becomes 2^53.
        ("eq 2^53+1 integer", "eq", serde_json::json!(9_007_199_254_740_993_i64), vec![]),
        ("neq 2^53+1 integer", "neq", serde_json::json!(9_007_199_254_740_993_i64), all.to_vec()),
        ("lt 2^53+1 integer", "lt", serde_json::json!(9_007_199_254_740_993_i64),
            vec!["minus-2-63", "2-53-minus-1", "2-53"]),
        ("lte 2^53+1 integer", "lte", serde_json::json!(9_007_199_254_740_993_i64),
            vec!["minus-2-63", "2-53-minus-1", "2-53"]),
        ("gt 2^53+1 integer", "gt", serde_json::json!(9_007_199_254_740_993_i64),
            vec!["2-53-plus-2", "2-63-below", "2-63", "2-63-above"]),
        ("gte 2^53+1 integer", "gte", serde_json::json!(9_007_199_254_740_993_i64),
            vec!["2-53-plus-2", "2-63-below", "2-63", "2-63-above"]),
        ("eq 2^53 integer", "eq", serde_json::json!(9_007_199_254_740_992_i64), vec!["2-53"]),
        ("lt 2^53 integer", "lt", serde_json::json!(9_007_199_254_740_992_i64),
            vec!["minus-2-63", "2-53-minus-1"]),
        ("gte 2^53 integer", "gte", serde_json::json!(9_007_199_254_740_992_i64),
            vec!["2-53", "2-53-plus-2", "2-63-below", "2-63", "2-63-above"]),
        ("eq 2^53-1 integer", "eq", serde_json::json!(9_007_199_254_740_991_i64), vec!["2-53-minus-1"]),
        ("eq 2^53+2 integer", "eq", serde_json::json!(9_007_199_254_740_994_i64), vec!["2-53-plus-2"]),
        ("eq 2^53+3 integer", "eq", serde_json::json!(9_007_199_254_740_995_i64), vec![]),
        ("lt 2^53+3 integer", "lt", serde_json::json!(9_007_199_254_740_995_i64),
            vec!["minus-2-63", "2-53-minus-1", "2-53", "2-53-plus-2"]),
        // Int64.max is 2^63-1, not a Double. Rounded, it becomes 2^63.
        ("eq Int64.max", "eq", serde_json::json!(i64::MAX), vec![]),
        ("lte Int64.max", "lte", serde_json::json!(i64::MAX),
            vec!["minus-2-63", "2-53-minus-1", "2-53", "2-53-plus-2", "2-63-below"]),
        ("gt Int64.max", "gt", serde_json::json!(i64::MAX), vec!["2-63", "2-63-above"]),
        ("eq Int64.min", "eq", serde_json::json!(i64::MIN), vec!["minus-2-63"]),
        ("lt Int64.min", "lt", serde_json::json!(i64::MIN), vec![]),
        // Int64.min+1 is not a Double. Rounded, it becomes -2^63.
        ("eq Int64.min+1", "eq", serde_json::json!(i64::MIN + 1), vec![]),
        ("lt Int64.min+1", "lt", serde_json::json!(i64::MIN + 1), vec!["minus-2-63"]),
        // A Double operand keeps its own value: the float distinction holds.
        ("eq 2^53 double", "eq", serde_json::json!(9_007_199_254_740_992.0_f64), vec!["2-53"]),
        ("eq 2^53+2 double", "eq", serde_json::json!(9_007_199_254_740_994.0_f64), vec!["2-53-plus-2"]),
        ("eq 2^63 double", "eq", serde_json::json!(9_223_372_036_854_775_808.0_f64), vec!["2-63"]),
        ("gt 2^63 double", "gt", serde_json::json!(9_223_372_036_854_775_808.0_f64), vec!["2-63-above"]),
    ];
    for (description, op, operand, expected) in vectors {
        let actual = matching_labels(&session, &dataset_id, op, operand);
        let mut want: Vec<String> = expected.iter().map(|label| (*label).to_owned()).collect();
        want.sort();
        assert_eq!(actual, want, "{description}: live query returned {actual:?}");
    }
}
