// codechi:test zit
use super::*;
use uuid::Uuid;

#[test]
fn dataset_column_summary_roundtrip() {
    let col = DatasetColumnSummary {
        name: "user_id".to_string(),
        data_type: "INTEGER".to_string(),
    };
    let json = serde_json::to_string(&col).unwrap();
    // Confirm camelCase keys are used in JSON output.
    assert!(json.contains("\"name\""), "expected 'name' key: {}", json);
    assert!(json.contains("\"dataType\""), "expected 'dataType' key: {}", json);
    let decoded: DatasetColumnSummary = serde_json::from_str(&json).unwrap();
    assert_eq!(col, decoded);
}

#[test]
fn dataset_handle_content_encode_decode_roundtrip() {
    let id = Uuid::new_v4();
    let content = DatasetHandleContent {
        dataset_id: id,
        columns: vec![
            DatasetColumnSummary {
                name: "col_a".to_string(),
                data_type: "TEXT".to_string(),
            },
            DatasetColumnSummary {
                name: "col_b".to_string(),
                data_type: "REAL".to_string(),
            },
        ],
        row_count: 42,
        source_description: "test fixture".to_string(),
        table_signature: None,
        column_signatures: None,
    };
    let json = content.encode().unwrap();
    // Confirm camelCase keys in the top-level struct.
    assert!(json.contains("\"datasetId\""), "expected 'datasetId' key");
    assert!(json.contains("\"rowCount\""), "expected 'rowCount' key");
    assert!(json.contains("\"sourceDescription\""), "expected 'sourceDescription' key");
    let decoded = DatasetHandleContent::decode(&json).unwrap();
    assert_eq!(content, decoded);
}

#[test]
fn dataset_handle_content_json_keys_match_swift() {
    // Verify exact key names; the JSON must stay byte-compatible with the Swift leg.
    let id = Uuid::parse_str("550e8400-e29b-41d4-a716-446655440000").unwrap();
    let content = DatasetHandleContent {
        dataset_id: id,
        columns: vec![],
        row_count: 0,
        source_description: "".to_string(),
        table_signature: None,
        column_signatures: None,
    };
    let json = content.encode().unwrap();
    let expected_keys = [
        "\"datasetId\"",
        "\"columns\"",
        "\"rowCount\"",
        "\"sourceDescription\"",
    ];
    for key in &expected_keys {
        assert!(json.contains(key), "missing key {} in: {}", key, json);
    }
}

#[test]
fn sentinel_embedding_model_id_is_nonempty() {
    // DrawerStore validates non-empty; confirm the sentinel passes.
    assert!(!DATASET_HANDLE_EMBEDDING_MODEL_ID.is_empty());
    assert_eq!(DATASET_HANDLE_EMBEDDING_MODEL_ID, "dataset-handle");
}
