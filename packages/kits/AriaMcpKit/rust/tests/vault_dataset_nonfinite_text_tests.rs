// codechi:test rit
//! Vault dataset import of FLOAT-hinted CSV cells (S-270), through the
//! selected-v2 dispatcher. Twins of Tests/Integration/AriaMCPIntegrationTests/VaultDatasetNonfiniteTextTests.swift.
//!
//! Each case files a one-row dataset in a source estate with `moot_file_dataset`,
//! exports it with `moot_vault_export`, replaces the companion CSV with the case's
//! lines, and imports the vault with `moot_vault_import` into a fresh estate. The
//! stored rows are read from that estate's dataset store, so a stored Float or Text
//! is observed as its variant, not as rendered JSON.

use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

use aria_mcp::{
    estate_registry::EstateRegistry,
};
use serving_lib::JsonValue;
use persistence_kit::types::TypedValue;
use serde_json::{json, Value};

use crate::scratch::ScratchDir;
use crate::test_support::SelectedV2Session;

/// Stored rows of the imported dataset, keyed by their `key` text column.
type StoredRows = BTreeMap<String, BTreeMap<String, TypedValue>>;

/// Calls a selected-v2 tool and returns its `structuredContent.data`. A refusal fails the test.
fn call_tool(session: &SelectedV2Session, name: &str, arguments: Value) -> Value {
    let arguments: BTreeMap<String, JsonValue> = arguments
        .as_object()
        .expect("tool arguments must be a JSON object")
        .iter()
        .map(|(key, value)| (key.clone(), JsonValue::try_from(value.clone()).unwrap()))
        .collect();
    let result = session
        .call(name, &arguments)
        .unwrap_or_else(|error| panic!("{name} must dispatch: {error:?}"));
    assert_eq!(result["isError"], json!(false), "{name} must succeed: {result}");
    result["structuredContent"]["data"].clone()
}

/// The Rust vault job completes before its launch returns; `moot_vault_job` must say so.
fn assert_job_complete(session: &SelectedV2Session, launch: &Value) {
    let job_id = launch["job_id"].as_str().expect("launch must return its job id");
    let job = call_tool(session, "moot_vault_job", json!({"job_id": job_id}));
    assert_eq!(job["status"], json!("complete"), "vault job must be complete: {job}");
}

/// Every `.csv` file under `dir`, at any depth.
fn csv_files(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in fs::read_dir(dir).expect("vault directory must be readable") {
        let path = entry.expect("vault directory entry").path();
        if path.is_dir() {
            found.extend(csv_files(&path));
        } else if path.extension().is_some_and(|ext| ext == "csv") {
            found.push(path);
        }
    }
    found
}

/// Files a one-row dataset (key TEXT, v FLOAT) in a source estate and exports it.
/// The companion CSV is replaced with `lines` joined by `eol`, the vault is imported
/// into a fresh estate, and the stored rows are returned keyed by `key`.
/// `lines[0]` is the CSV header; the rest are data rows.
fn import_vault_csv(lines: &[String], eol: &str) -> StoredRows {
    let scratch = ScratchDir::new("vault-nonfinite-text");
    let vault = scratch.path().to_str().expect("UTF-8 scratch path");

    let source = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    let filed = call_tool(&source, "moot_file_dataset", json!({
        "name": "nonfinite-text",
        "location": "vault/nonfinite-text",
        "columns": [{"name": "key", "type": "text"}, {"name": "v", "type": "float"}],
        "rows": [{"key": "seed", "v": 1.5}],
    }));
    let dataset_id: uuid::Uuid = filed["dataset_id"]
        .as_str()
        .expect("filed dataset must return its id")
        .parse()
        .expect("dataset id must be a UUID");

    let exported = call_tool(&source, "moot_vault_export", json!({
        "vaultPath": vault,
        "scope": "believed",
    }));
    assert_job_complete(&source, &exported);

    let csvs = csv_files(scratch.path());
    assert_eq!(csvs.len(), 1, "one dataset companion CSV expected: {csvs:?}");
    fs::write(&csvs[0], lines.join(eol) + eol).expect("companion CSV must be writable");

    let target = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    let imported = call_tool(&target, "moot_vault_import", json!({"vaultPath": vault}));
    assert_job_complete(&target, &imported);

    let storage = target.default.store.storage().expect("the estate has a storage layer");
    let dataset_store = storage.dataset_store().expect("the estate stores datasets");
    let rows = dataset_store
        .query_rows(dataset_id, None, &[], None, None, None)
        .expect("stored dataset rows must read");
    let data_rows = lines.len() - 1;
    assert_eq!(rows.len(), data_rows, "dataset imported {} of {data_rows} rows", rows.len());
    rows.into_iter()
        .map(|row| {
            let key = match row.values.get("key") {
                Some(TypedValue::Text(key)) => key.clone(),
                other => panic!("stored row has no text key: {other:?}"),
            };
            (key, row.values)
        })
        .collect()
}

/// The stored row for `key`; a missing row fails the test.
fn stored_row<'a>(rows: &'a StoredRows, key: &str) -> &'a BTreeMap<String, TypedValue> {
    rows.get(key).unwrap_or_else(|| panic!("row {key} was not imported"))
}

/// NaN, infinity and overflow spellings with varied casing and signs.
/// Each stored cell is the exact parsed text.
#[test]
fn vault_import_keeps_nonfinite_float_spellings_as_parsed_text() {
    let spellings = [
        "NaN", "nan", "NAN", "+NaN", "-NaN", "-nan",
        "inf", "INF", "+inf", "-inf", "infinity", "Infinity", "INFINITY",
        "+Infinity", "-Infinity",
        "1e309", "-1e309", "1e400",
    ];
    let mut lines = vec!["key,v".to_owned()];
    lines.extend(spellings.iter().map(|spelling| format!("{spelling},{spelling}")));
    let rows = import_vault_csv(&lines, "\n");
    for spelling in spellings {
        assert_eq!(
            stored_row(&rows, spelling).get("v"),
            Some(&TypedValue::Text(spelling.to_owned())),
            "nonfinite cell {spelling}",
        );
    }
}

/// Cell text is trimmed and unquoted before the parse, and the trimmed text is what is
/// kept. CRLF line endings are used for this case.
#[test]
fn vault_import_trims_and_unquotes_float_cells_before_nonfinite_text() {
    let lines = [
        "key,v",
        "padded-nan, NaN ",
        "quoted-neg-inf,\"-inf\"",
        "padded-infinity,  Infinity  ",
        "quoted-overflow,\"1e400\"",
        "quoted-comma,\"1,5\"",
        "quoted-finite,\"  2.5  \"",
    ].map(str::to_owned);
    let rows = import_vault_csv(&lines, "\r\n");
    let expected = [
        ("padded-nan", TypedValue::Text("NaN".to_owned())),
        ("quoted-neg-inf", TypedValue::Text("-inf".to_owned())),
        ("padded-infinity", TypedValue::Text("Infinity".to_owned())),
        ("quoted-overflow", TypedValue::Text("1e400".to_owned())),
        ("quoted-comma", TypedValue::Text("1,5".to_owned())),
        ("quoted-finite", TypedValue::Float(2.5)),
    ];
    for (key, value) in expected {
        assert_eq!(
            stored_row(&rows, key).get("v"),
            Some(&value),
            "trimmed or quoted cell {key}",
        );
    }
}

/// Finite spellings, including the largest finite double and an Int64-range
/// integer not exactly representable as f64, stay FLOAT.
#[test]
fn vault_import_keeps_finite_float_spellings_as_float() {
    let vectors: [(&str, f64); 8] = [
        ("0", 0.0),
        ("1.5", 1.5),
        ("-2.25", -2.25),
        ("1e-5", 1e-5),
        ("1e308", 1e308),
        ("-1e308", -1e308),
        ("1.7976931348623157e308", f64::MAX),
        ("9223372036854775807", 9_223_372_036_854_775_808.0),
    ];
    let mut lines = vec!["key,v".to_owned()];
    lines.extend(vectors.iter().map(|(spelling, _)| format!("{spelling},{spelling}")));
    let rows = import_vault_csv(&lines, "\n");
    for (spelling, expected) in vectors {
        assert_eq!(
            stored_row(&rows, spelling).get("v"),
            Some(&TypedValue::Float(expected)),
            "finite cell {spelling}",
        );
    }
}

/// An empty cell, a whitespace-only cell (trimmed to empty) and an empty quoted cell
/// all become null.
#[test]
fn vault_import_keeps_empty_float_cells_as_null() {
    let lines = ["key,v", "empty,", "blank,   ", "quoted-empty,\"\""].map(str::to_owned);
    let rows = import_vault_csv(&lines, "\n");
    for key in ["empty", "blank", "quoted-empty"] {
        assert_eq!(stored_row(&rows, key).get("v"), Some(&TypedValue::Null), "empty cell {key}");
    }
}

/// A header without the FLOAT column leaves every cell absent, which is null.
#[test]
fn vault_import_keeps_missing_float_column_as_null() {
    let lines = ["key", "absent-1", "absent-2"].map(str::to_owned);
    let rows = import_vault_csv(&lines, "\n");
    for key in ["absent-1", "absent-2"] {
        assert_eq!(stored_row(&rows, key).get("v"), Some(&TypedValue::Null), "missing column for {key}");
    }
}

/// Non-numeric text in a FLOAT column stays text.
#[test]
fn vault_import_keeps_non_numeric_float_cells_as_text() {
    let cells = ["abc", "1.5x", "12 34", "--1", "NaNa"];
    let mut lines = vec!["key,v".to_owned()];
    lines.extend(cells.iter().enumerate().map(|(index, cell)| format!("word-{index},{cell}")));
    let rows = import_vault_csv(&lines, "\n");
    for (index, cell) in cells.iter().enumerate() {
        let key = format!("word-{index}");
        assert_eq!(
            stored_row(&rows, &key).get("v"),
            Some(&TypedValue::Text(cell.to_string())),
            "non-numeric cell {cell}",
        );
    }
}

/// Swift parses this hex overflow as nonfinite; Rust rejects it. Both keep text.
/// This control does not establish whether finite hexadecimal floats are accepted.
#[test]
fn vault_import_keeps_hex_overflow_spelling_as_text_control() {
    let lines = ["key,v", "hex-overflow,0x1p1024"].map(str::to_owned);
    let rows = import_vault_csv(&lines, "\n");
    assert_eq!(
        stored_row(&rows, "hex-overflow").get("v"),
        Some(&TypedValue::Text("0x1p1024".to_owned())),
    );
}
