//! `detect_format`: which import files are recognized as MOOT JSON.
//!
//! Integration group: it writes and reads an import file in a temporary
//! directory.

use mootx01_cli::test_support::community::transfer::detect_format;
use serde_json::json;
use std::fs;

#[test]
fn detects_only_recognized_object_version() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("input.json");
    assert_eq!(detect_format(&path).to_json(), json!({"name":"Unknown","recognized":false}));
    for (contents, expected) in [(r#"{"format_version":1}"#, json!({"name":"MOOT JSON","recognized":true})), (r#"{"format_version":2}"#, json!({"name":"Unknown","recognized":false})), (r#"{}"#, json!({"name":"Unknown","recognized":false})), (r#"[]"#, json!({"name":"Unknown","recognized":false})), ("not json", json!({"name":"Unknown","recognized":false}))] {
        fs::write(&path, contents).unwrap();
        assert_eq!(detect_format(&path).to_json(), expected, "{contents}");
    }
}
