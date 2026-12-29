// codechi:test rit
//! Tests of the keystones projection's dense fields.

use std::collections::BTreeMap;

use serving_lib::JsonValue;
use crate::v2::recall_lens::{V2RecallLensOperation, V2RecallLensResult};

use super::project_data;

/// Dense fields appear for admissible keystones rows. The row struct
/// carries subject, best_span, event_time; project_data maps them
/// to subject, bestSpan, eventTime in the wire schema.
#[test]
fn keystones_lower_projects_dense_fields_for_admissible_rows() {
    let mut r: BTreeMap<String, JsonValue> = BTreeMap::new();
    r.insert("memory_id".to_owned(), JsonValue::String("abc-123".to_owned()));
    r.insert("centrality".to_owned(), JsonValue::Double(0.8));
    r.insert("subject".to_owned(), JsonValue::String("test subject".to_owned()));
    r.insert("best_span".to_owned(), JsonValue::String("best span text".to_owned()));
    r.insert("event_time".to_owned(), JsonValue::String("2024-01-01T00:00:00Z".to_owned()));
    let ks = V2RecallLensResult {
        operation: V2RecallLensOperation::LensKeystones,
        rows: vec![r],
    };
    let data = project_data(&ks).expect("project must succeed");
    let keystones = data["keystones"].as_array().expect("keystones array");
    let k = &keystones[0];
    assert_eq!(k["id"], serde_json::json!("abc-123"));
    assert_eq!(k["centrality"], serde_json::json!(0.8));
    assert_eq!(k["subject"], serde_json::json!("test subject"));
    assert_eq!(k["bestSpan"], serde_json::json!("best span text"));
    assert_eq!(k["eventTime"], serde_json::json!("2024-01-01T00:00:00Z"));
}

/// Gated keystones row (restricted/secret): id and centrality only,
/// subject/bestSpan/eventTime absent from the wire schema.
#[test]
fn keystones_lower_projects_no_dense_fields_for_gated_rows() {
    let mut r: BTreeMap<String, JsonValue> = BTreeMap::new();
    r.insert("memory_id".to_owned(), JsonValue::String("gated-456".to_owned()));
    r.insert("centrality".to_owned(), JsonValue::Double(0.5));
    // No subject, best_span, event_time — gated row.
    let ks = V2RecallLensResult {
        operation: V2RecallLensOperation::LensKeystones,
        rows: vec![r],
    };
    let data = project_data(&ks).expect("project must succeed");
    let keystones = data["keystones"].as_array().expect("keystones array");
    let k = &keystones[0];
    assert_eq!(k["id"], serde_json::json!("gated-456"));
    assert!(k["subject"].is_null(), "gated row must not expose subject");
    assert!(k["bestSpan"].is_null(), "gated row must not expose bestSpan");
    assert!(k["eventTime"].is_null(), "gated row must not expose eventTime");
}
