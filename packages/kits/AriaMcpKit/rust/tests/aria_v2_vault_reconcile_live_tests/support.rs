//! Setup shared by the vault reconcile tests: the `args!` argument-map macro,
//! the vault fixtures, reconcile result readers, catalog schema reader and validator.

use std::{collections::{BTreeMap, HashSet}, fs, path::{Path, PathBuf}};

use crate::scratch;
use scratch::ScratchDir;

use crate::test_support;

use serving_lib::{JSONRPCRequest, JsonValue, ResponsePayload};
use vault_kit::VaultExportManifest;
use test_support::SelectedV2Session;

macro_rules! args {
    () => { BTreeMap::new() };
    ( $( $k:expr => $v:expr ),+ $(,)? ) => {{
        let mut values = BTreeMap::new();
        $( values.insert($k.to_owned(), JsonValue::try_from(serde_json::json!($v)).unwrap()); )+
        values
    }};
}

/// A fresh vault directory for one test. The scratch guard owns it and must stay
/// bound for the whole test. Each guard has a UUID in its name, so parallel tests
/// never share a vault.
pub(super) fn vault() -> (ScratchDir, PathBuf) {
    let scratch = ScratchDir::new("aria-v2-reconcile");
    let path = scratch.path().to_path_buf();
    (scratch, path)
}

pub(super) fn write_note(vault: &Path, path: &str, body: &str) {
    let target = vault.join(path);
    if let Some(parent) = target.parent() { fs::create_dir_all(parent).unwrap(); }
    fs::write(target, format!("# {path}\n\n{body}\n")).unwrap();
}

pub(super) fn empty_certified_manifest(vault: &Path) {
    VaultExportManifest::merge(&BTreeMap::new(), 0, vault).unwrap();
}

pub(super) fn reconcile(session: &SelectedV2Session, vault: &Path, apply: bool) -> serde_json::Value {
    session.call("moot_vault_reconcile", &args![
        "vaultPath" => vault.to_str().unwrap(),
        "apply" => apply,
    ]).expect("selected-v2 vault reconcile must return an envelope")
}

pub(super) fn data(result: &serde_json::Value) -> &serde_json::Value {
    assert_eq!(result["isError"], serde_json::json!(false), "reconcile must succeed: {result:?}");
    &result["structuredContent"]["data"]
}

pub(super) fn paths(result: &serde_json::Value, field: &str) -> HashSet<String> {
    data(result)[field].as_array().unwrap().iter()
        .map(|path| path.as_str().unwrap().to_owned()).collect()
}

pub(super) fn only(path: &str) -> HashSet<String> {
    HashSet::from([path.to_owned()])
}

pub(super) fn reconcile_data_schema(session: &SelectedV2Session) -> serde_json::Value {
    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(serde_json::json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"})).unwrap())
        .expect("tools/list decodes");
    let ResponsePayload::Result(listed) = session.dispatcher.handle(&request).payload else {
        panic!("tools/list must answer with a result");
    };
    let listed = serving_lib::to_sj(listed);
    let descriptor = listed["tools"].as_array().unwrap().iter()
        .find(|tool| tool["name"] == "moot_vault_reconcile").expect("reconcile must be listed");
    let schema = &descriptor["outputSchema"]["properties"]["data"];
    assert!(schema.is_object(), "reconcile data schema must be present");
    schema.clone()
}

pub(super) fn validate_json_schema(value: &serde_json::Value, schema: &serde_json::Value, path: &str) {
    let schema = schema.as_object().expect("schema is an object");
    match schema.get("type").and_then(|v| v.as_str()) {
        Some("object") => {
            let object = value.as_object().unwrap_or_else(|| panic!("{path}: expected object, got {value}"));
            if let Some(required) = schema.get("required").and_then(|v| v.as_array()) {
                for key in required.iter().filter_map(|v| v.as_str()) {
                    assert!(object.contains_key(key), "{path}: required key {key} is missing");
                }
            }
            if schema.get("additionalProperties") == Some(&serde_json::json!(false)) {
                if let Some(properties) = schema.get("properties").and_then(|v| v.as_object()) {
                    for key in object.keys() {
                        assert!(properties.contains_key(key), "{path}: undeclared key {key}");
                    }
                    for (key, child_schema) in properties {
                        if let Some(child) = object.get(key) {
                            validate_json_schema(child, child_schema, &format!("{path}.{key}"));
                        }
                    }
                }
            }
        }
        Some("array") => {
            let array = value.as_array().unwrap_or_else(|| panic!("{path}: expected array, got {value}"));
            if let Some(items) = schema.get("items") {
                for (index, child) in array.iter().enumerate() {
                    validate_json_schema(child, items, &format!("{path}[{index}]"));
                }
            }
        }
        Some("string") => assert!(value.is_string(), "{path}: expected string, got {value}"),
        _ => {}
    }
}

pub(super) fn drawer_contents(session: &SelectedV2Session) -> Vec<String> {
    let coord = session.coord.lock().unwrap();
    coord.all_drawers(&session.default.handle).unwrap().into_iter().map(|drawer| drawer.content).collect()
}
