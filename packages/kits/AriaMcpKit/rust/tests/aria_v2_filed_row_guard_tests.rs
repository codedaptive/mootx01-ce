// codechi:test rit
//! Guards filed memory visibility and readback through the selected-v2 dispatcher.
//! Swift twins: Tests/AriaMCPTests/AriaV2FiledRowGuardTests.swift.

use std::collections::BTreeMap;

use aria_mcp::estate_registry::EstateRegistry;
use serving_lib::JsonValue;
use serde_json::{json, Value};

use crate::test_support::SelectedV2Session;

fn arguments(value: Value) -> BTreeMap<String, JsonValue> {
    serving_lib::JsonValue::try_from(value).ok().and_then(|value| value.as_object().cloned()).expect("test arguments are an object")
}

// Guard, not fail-first: restores coverage removed from MootFoundationModelsKit under R-338.
#[test]
fn default_search_leaves_a_secret_filing_out_of_the_rows() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let normal = session.call("moot_file_memory", &arguments(json!({
        "content": "quartzbadger shared normal record", "subject": "Normal field note",
        "location": "guard/notes", "wing": "guard-ceiling", "impatient": true
    }))).expect("normal filing dispatches");
    assert_eq!(normal["isError"], json!(false), "normal filing: {normal}");
    let secret = session.call("moot_file_memory", &arguments(json!({
        "content": "quartzbadger shared secret record", "subject": "Unique confidential field note",
        "location": "guard/notes", "wing": "guard-ceiling", "sensitivity": "secret", "impatient": true
    }))).expect("secret filing dispatches");
    assert_eq!(secret["isError"], json!(false), "secret filing: {secret}");
    let reply = session.call("moot_memory_search", &arguments(json!({
        "query": "quartzbadger", "wing": "guard-ceiling"
    }))).expect("search dispatches");
    assert_eq!(reply["isError"], json!(false), "search: {reply}");
    let rows = reply["structuredContent"]["data"]["results"].as_array().expect("results array");
    assert!(rows.iter().any(|row| row["memory_id"] == normal["structuredContent"]["data"]["memory_id"]), "normal filing is returned: {reply}");
    assert!(!rows.iter().any(|row| row["memory_id"] == secret["structuredContent"]["data"]["memory_id"]), "secret filing is excluded: {reply}");
    assert!(!serde_json::to_string(&reply).expect("reply serializes").contains("Unique confidential field note"), "secret subject is absent from the reply: {reply}");
}

// Guard, not fail-first: restores coverage removed from MootFoundationModelsKit under R-338.
#[test]
fn impatient_filing_is_searchable_with_its_subject() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let filed = session.call("moot_file_memory", &arguments(json!({
        "content": "copperotter field observation about a river", "subject": "River observation",
        "location": "guard/notes", "wing": "guard-impatient", "impatient": true
    }))).expect("filing dispatches");
    assert_eq!(filed["isError"], json!(false), "filing: {filed}");
    let reply = session.call("moot_memory_search", &arguments(json!({
        "query": "copperotter", "wing": "guard-impatient"
    }))).expect("search dispatches");
    assert_eq!(reply["isError"], json!(false), "search: {reply}");
    let rows = reply["structuredContent"]["data"]["results"].as_array().expect("results array");
    assert!(rows.iter().any(|row| row["memory_id"] == filed["structuredContent"]["data"]["memory_id"] && row["subject"] == json!("River observation")), "filed id and subject appear together: {reply}");
}

// Guard, not fail-first: restores coverage removed from MootFoundationModelsKit under R-338.
// Rust renders public; Swift renders public_. The wire spelling fix and INTERFACE bump
// are deferred under the coordinator's R-324 ruling, so this checks state and trust only.
#[test]
fn public_filing_reads_back_public_active_and_trusted() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    let filed = session.call("moot_file_memory", &arguments(json!({
        "content": "A public field observation", "subject": "Public observation",
        "location": "guard/notes", "exportability": "public"
    }))).expect("filing dispatches");
    assert_eq!(filed["isError"], json!(false), "filing: {filed}");
    let reply = session.call("moot_memory_get", &arguments(json!({
        "memory_id": filed["structuredContent"]["data"]["memory_id"], "depth": "full"
    }))).expect("get dispatches");
    assert_eq!(reply["isError"], json!(false), "get: {reply}");
    let memories = reply["structuredContent"]["data"]["memories"].as_array().expect("memories array");
    assert_eq!(memories.len(), 1, "one memory returned: {reply}");
    assert_eq!(memories[0]["state"], json!("active"), "active state: {reply}");
    assert!(["verbatim", "observed", "imported", "canonical"].contains(&memories[0]["trust"].as_str().expect("trust string")), "recognized trust: {reply}");
}
