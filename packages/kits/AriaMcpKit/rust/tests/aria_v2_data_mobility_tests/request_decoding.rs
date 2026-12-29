// codechi:test rit
use std::collections::BTreeMap;

use serving_lib::JsonValue;
use aria_mcp::v2::data_mobility::*;

use super::support::{arguments, uuid, DATASET, ESTATE, JOB};

#[test]
fn frozen_mission02_requests_are_strict_and_preserve_argument_spelling() {
    let palace = V2PalaceImportRequest::decode(&arguments([
        ("palace_path", JsonValue::String("/tmp/palace".to_owned())),
        ("mode", JsonValue::String("background".to_owned())),
        ("estate_id", JsonValue::String(ESTATE.to_owned())),
    ])).unwrap();
    assert_eq!(palace.mode, Some(V2ImportMode::Background));

    let dataset = V2FileDatasetRequest::decode(&arguments([
        ("name", JsonValue::String("events".to_owned())), ("location", JsonValue::String("lab".to_owned())),
        ("columns", JsonValue::Array(vec![])), ("rows", JsonValue::Array(vec![])),
        ("sensitivity", JsonValue::String("restricted".to_owned())),
    ])).unwrap();
    assert_eq!(dataset.sensitivity, Some(V2DatasetSensitivity::Restricted));
    for invalid in [
        arguments([
            ("name", JsonValue::String("events".to_owned())),
            ("location", JsonValue::String("lab".to_owned())),
        ]),
        arguments([
            ("name", JsonValue::String("events".to_owned())),
            ("location", JsonValue::String("lab".to_owned())),
            ("rows", JsonValue::Array(vec![])),
            ("csv_path", JsonValue::String("/tmp/events.csv".to_owned())),
        ]),
    ] {
        // The exclusive pair, rendered on the wire as `$['rows','csv_path']`.
        assert_eq!(V2FileDatasetRequest::decode(&invalid).unwrap_err().path, "rows|csv_path");
    }

    let invalid_limit = V2DatasetQueryRequest::decode(&arguments([
        ("dataset_id", JsonValue::String(DATASET.to_owned())), ("limit", JsonValue::Integer(0)),
    ])).unwrap_err();
    assert_eq!(invalid_limit.path, "$.limit");

    let unknown = V2VaultStatusRequest::decode(&arguments([
        ("vaultPath", JsonValue::String("/tmp/vault".to_owned())), ("estate_id", JsonValue::String(ESTATE.to_owned())),
    ])).unwrap_err();
    assert_eq!(unknown.path, "$.estate_id");

    let job = V2VaultJobRequest::decode(&arguments([("job_id", JsonValue::String(JOB.to_uppercase()))])).unwrap();
    assert_eq!(job.job_id, uuid(JOB));
}

#[test]
fn dataset_predicates_and_ordering_enforce_the_bounded_v2_grammar() {
    fn nested(depth: usize) -> JsonValue {
        if depth == 1 {
            serde_json::json!({"col":"count","op":"gte","val":1}).try_into().unwrap()
        } else {
            serde_json::json!({"and":[serving_lib::to_sj(nested(depth - 1))]}).try_into().unwrap()
        }
    }
    fn request(predicate: JsonValue) -> JsonValue {
        arguments([
            ("dataset_id", JsonValue::String(DATASET.to_owned())),
            ("where", predicate),
        ])
    }

    let mut valid = request(nested(8));
    if let JsonValue::Object(arguments) = &mut valid {
        arguments.insert(
            "order_by".to_owned(),
            serde_json::json!([{"col":"count","dir":"desc"}]).try_into().unwrap(),
        );
    }
    V2DatasetQueryRequest::decode(&valid).unwrap();
    V2DatasetQueryRequest::decode(&request(
        serde_json::json!({"col":"active","op":"eq","val":true}).try_into().unwrap(),
    )).unwrap();

    let invalid = [
        serde_json::json!({"col":"count","op":"eq","val":null}).try_into().unwrap(),
        serde_json::json!({"col":"active","op":"gt","val":true}).try_into().unwrap(),
        serde_json::json!({"col":"count","op":"is_null","val":1}).try_into().unwrap(),
        serde_json::json!({"and":[]}).try_into().unwrap(),
        serde_json::json!({"and":[{"col":"x","op":"eq","val":1}],"or":[{"col":"x","op":"eq","val":1}]}).try_into().unwrap(),
        nested(9),
        JsonValue::Object(BTreeMap::from([(
            "and".to_owned(),
            JsonValue::Array((0..128).map(|_| nested(1)).collect()),
        )])),
    ];
    for predicate in invalid {
        assert!(V2DatasetQueryRequest::decode(&request(predicate)).is_err());
    }

    assert!(V2DatasetQueryRequest::decode(&arguments([
        ("dataset_id", JsonValue::String(DATASET.to_owned())),
        ("order_by", serde_json::json!([{"col":"count","dir":"ascending"}]).try_into().unwrap()),
    ])).is_err());
    assert!(V2DatasetQueryRequest::decode(&arguments([
        ("dataset_id", JsonValue::String(DATASET.to_owned())),
        ("limit", JsonValue::Integer(1_001)),
        ("columns", JsonValue::Array(vec![JsonValue::Integer(1)])),
    ])).is_err());
}

#[test]
fn maintenance_controls_require_explicit_wing_scope_and_preserve_import_topic_defaults() {
    let request = V2ReindexRequest::decode(&serde_json::json!({}).try_into().unwrap()).unwrap();
    assert_eq!(request.scope, "estate");
    assert_eq!(request.lanes, "all");
    for invalid in [serde_json::json!({"scope":"wing"}),
        serde_json::json!({"wing_id":ESTATE}), serde_json::json!({"scope":"room"}),
        serde_json::json!({"lanes":"unknown"})] {
        assert!(V2ReindexRequest::decode(&invalid.try_into().unwrap()).is_err());
    }
    let scoped = V2ReindexRequest::decode(&serde_json::json!({"scope":"wing","wing_id":ESTATE,"lanes":"dense"}).try_into().unwrap()).unwrap();
    assert_eq!(scoped.wing_id, Some(uuid(ESTATE)));
    assert_eq!(scoped.lanes, "dense");
    let json = V2JsonImportRequest::decode(&serde_json::json!({"path":"seed.json"}).try_into().unwrap()).unwrap();
    assert_eq!(json.topics, "cycle");
    assert!(!json.return_id_map);
    let palace = V2PalaceImportRequest::decode(&serde_json::json!({"palace_path":"palace","topics":"now"}).try_into().unwrap()).unwrap();
    assert_eq!(palace.topics, "now");
    assert_eq!(palace.mode, None);
    assert!(V2JsonImportRequest::decode(&serde_json::json!({"path":"seed.json","topics":"later"}).try_into().unwrap()).is_err());
    assert!(V2PalaceImportRequest::decode(&serde_json::json!({"palace_path":"palace","topics":true}).try_into().unwrap()).is_err());
}
