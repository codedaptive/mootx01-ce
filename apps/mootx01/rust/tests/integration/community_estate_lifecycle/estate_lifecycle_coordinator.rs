//! `EstateLifecycleCoordinator`: every endpoint's response matches the
//! community-1.1 contract's state shapes.
//!
//! Integration group: it reads contract.json from disk and runs the endpoints over a temporary directory.

use mootx01_cli::test_support::community::{call, setup, OP, PLAN};
use serde_json::{json, Value};
use std::{fs, path::PathBuf};
use uuid::Uuid;

fn validate_type(value: &Value, kind: &str, types: &Value) {
    if let Some(element) = kind.strip_suffix("[]") {
        for item in value.as_array().unwrap() { validate_type(item, element, types); }
        return;
    }
    match kind {
        "uuid" => { Uuid::parse_str(value.as_str().unwrap()).unwrap(); }
        "nonempty-string" | "reason-code" => assert!(!value.as_str().unwrap().is_empty()),
        "nonnegative-integer" => assert!(value.as_i64().unwrap() >= 0),
        "boolean" => assert!(value.is_boolean()),
        _ => {
            let fields = types[kind]["fields"].as_object().unwrap();
            for (name, field_type) in fields {
                validate_type(&value[name], field_type.as_str().unwrap(), types);
            }
        }
    }
}
#[test]
fn a3_e11_all_responses_validate_against_contract_shape() {
    let (_dir, _, d) = setup(false);
    let contract: Value = serde_json::from_slice(&fs::read(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../Contracts/community-1.1/contract.json")).unwrap()).unwrap();
    let types = &contract["types"];
    let variants = types["EstateLifecycleState"]["variants"].as_object().unwrap();
    let responses = [
        call(&d, "inspect", json!({})), call(&d, "create", json!({"name":"Shape Test"})),
        call(&d, "open", json!({"estateID":OP})), call(&d, "migrate", json!({"planID":PLAN})),
        call(&d, "recover", json!({"choiceID":"restore-last-good"})), call(&d, "cancel", json!({"operationID":OP})),
    ];
    for response in responses {
        let variant = variants.get(response["state"].as_str().unwrap()).unwrap().as_object().unwrap();
        for (field, kind) in variant { validate_type(&response[field], kind.as_str().unwrap(), types); }
    }
}
