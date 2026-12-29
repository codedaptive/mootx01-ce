use serde_json::{json, Value};

#[test]
fn member_text_features_is_an_optional_bool() {
    let rows: [(&str, Option<Value>, Option<bool>); 5] = [
        ("absent", None, Some(false)),
        ("true", Some(json!(true)), Some(true)),
        ("null", Some(Value::Null), None),
        ("1", Some(json!(1)), None),
        ("\"true\"", Some(json!("true")), None),
    ];
    let dir = tempfile::tempdir().unwrap();
    for (name, text_features, expected) in rows {
        let mut manifest = json!({
            "schema_version": 2, "architecture": "gliclass-finder-member-v1", "runtime": "gliclass-onnx",
            "labels": ["age"], "max_labels": 1, "sequence_length": 1088, "temperature": 1.25,
            "class_token_pooling": "first"
        });
        if let Some(text_features) = text_features {
            manifest["text_features"] = text_features;
        }
        std::fs::write(dir.path().join("member_manifest.json"), serde_json::to_vec(&manifest).unwrap()).unwrap();
        let loaded = fact_extraction_kit_providers::gliclass_member::GliclassMemberManifest::load(dir.path(), "gliclass-onnx");
        match expected {
            Some(flag) => assert_eq!(loaded.unwrap().text_features, flag, "{name}"),
            None => assert_eq!(loaded.unwrap_err(), "invalid GLiClass finder member", "{name}"),
        }
    }
}

#[test]
fn member_class_token_pooling_must_be_a_string() {
    let rows: [(&str, Value, Result<(), &str>); 7] = [
        ("\"first\"", json!("first"), Ok(())),
        ("null", Value::Null, Err("invalid GLiClass finder member")),
        ("7", json!(7), Err("invalid GLiClass finder member")),
        ("true", json!(true), Err("invalid GLiClass finder member")),
        ("{\"first\": null}", json!({"first": null}), Err("invalid GLiClass finder member")),
        ("{\"average\": null}", json!({"average": null}), Err("invalid GLiClass finder member")),
        ("{}", json!({}), Err("invalid GLiClass finder member")),
    ];
    let dir = tempfile::tempdir().unwrap();
    for (name, pooling, expected) in rows {
        std::fs::write(dir.path().join("member_manifest.json"), serde_json::to_vec(&json!({
            "schema_version": 2, "architecture": "gliclass-finder-member-v1", "runtime": "gliclass-onnx",
            "labels": ["age"], "max_labels": 1, "sequence_length": 1088, "temperature": 1.25,
            "class_token_pooling": pooling
        })).unwrap()).unwrap();
        let loaded = fact_extraction_kit_providers::gliclass_member::GliclassMemberManifest::load(dir.path(), "gliclass-onnx");
        assert_eq!(loaded.map(|_| ()),expected.map_err(String::from), "{name}");
    }
}
