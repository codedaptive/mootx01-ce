// codechi:test rit
use std::{collections::BTreeMap, sync::Arc};

use locus_kit::adjectives::AdjectiveSensitivity;
use persistence_kit::{types::TypedValue, Column, StoragePredicate};
use serde_json::{json, Value};
use crate::{
    community_handler::{AuthenticatedLane, ManagerLaneCapability},
    dispatcher::Dispatcher,
    estate_registry::EstateRegistry,
};
use serving_lib::{JSONRPCRequest, ResponsePayload};

fn request(name: &str, arguments: Value, provider: bool) -> JSONRPCRequest {
    let mut params = json!({"name":name,"arguments":arguments});
    if provider {
        params["first_party_provider"] = json!({"contract_version":"1.3.0","aria_supported_version":"v2","capability_digest":"071b40ea4ca8c4f2df722d102e41ee643bc6c26a3bcdbb2b0a326a42f17c4e47"});
    }
    JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":params})).unwrap()).unwrap()
}

fn result(payload: ResponsePayload) -> Value {
    let ResponsePayload::Result(value) = payload else { panic!("expected tool result") };
    let value = serving_lib::to_sj(value);
    value
}

fn restricted_fixture() -> (Dispatcher, String) {
    let dispatcher = Dispatcher::new(EstateRegistry::new_inmemory(), "test", "1", "test", None);
    let filed = result(dispatcher.handle(&request("moot_file_memory", json!({"content":"restricted lake path marker", "subject":"restricted lake path marker", "location":"notes", "wing":"private test", "sensitivity":"restricted", "impatient":true}), false)).payload);
    assert_eq!(filed["isError"], false, "{filed}");
    let id = filed["structuredContent"]["data"]["memory_id"].as_str().unwrap().to_owned();
    dispatcher.sensitivity_ledger.grant_secret(i64::MAX - 1_800_000);
    assert!(dispatcher.sensitivity_ledger.is_secret_granted(0));
    (dispatcher, id)
}

#[test]
fn manager_precise_recall_does_not_inherit_live_secret_grant() {
    let dispatcher = Dispatcher::new(EstateRegistry::new_inmemory(), "test", "1", "test", None);
    let mut ids = Vec::new();
    for sensitivity in ["normal", "restricted"] {
        let filed = result(dispatcher.handle(&request("moot_file_memory", json!({"content":"recall ceiling shared marker", "subject":format!("recall ceiling {sensitivity}"), "location":"notes", "wing":"private test", "sensitivity":sensitivity, "impatient":true}), false)).payload);
        assert_eq!(filed["isError"], false, "{filed}");
        ids.push(filed["structuredContent"]["data"]["memory_id"].as_str().unwrap().to_owned());
    }
    dispatcher.sensitivity_ledger.grant_secret(i64::MAX - 1_800_000);
    assert!(dispatcher.sensitivity_ledger.is_secret_granted(0));
    let arguments = json!({"query":"recall ceiling shared marker"});
    let open = result(dispatcher.handle(&request("moot_recall_precise", arguments.clone(), false)).payload);
    assert_eq!(open["isError"], false, "{open}");
    assert!(!open["structuredContent"]["data"]["results"].as_array().unwrap().iter().any(|row| row["id"] == ids[1]), "open precise recall also excludes the restricted fixture: {open}");
    let manager = result(dispatcher.handle_authenticated(&request("moot_recall_precise", arguments, true), &AuthenticatedLane::manager_session(&ManagerLaneCapability::issue())).expect("an id-bearing request is answered").payload);
    assert_eq!(manager["isError"], false, "{manager}");
    let rows = manager["structuredContent"]["data"]["results"].as_array().unwrap();
    assert!(rows.iter().any(|row| row["id"] == ids[0]), "manager recall must find the normal fixture: {manager}");
    assert!(!rows.iter().any(|row| row["id"] == ids[1]), "{manager}");
}

#[test]
fn manager_fact_search_does_not_inherit_live_secret_grant() {
    let (dispatcher, id) = restricted_fixture();
    let filed = result(dispatcher.handle(&request("moot_file_fact", json!({"subject":"restricted source marker", "predicate":"is", "object":"hidden", "source_memory_id":id}), false)).payload);
    assert_eq!(filed["isError"], false, "{filed}");
    let fact = filed["structuredContent"]["data"]["fact_id"].as_str().unwrap();
    let arguments = json!({"subject":"restricted source marker"});
    let open = result(dispatcher.handle(&request("moot_fact_search", arguments.clone(), false)).payload);
    assert_eq!(open["isError"], false, "{open}");
    assert!(open["structuredContent"]["data"]["facts"].as_array().unwrap().iter().any(|row| row["fact_id"] == fact), "open search must find the sourced fact: {open}");
    let manager = result(dispatcher.handle_authenticated(&request("moot_fact_search", arguments, true), &AuthenticatedLane::manager_session(&ManagerLaneCapability::issue())).expect("an id-bearing request is answered").payload);
    assert_eq!(manager["isError"], false, "{manager}");
    assert!(!manager["structuredContent"]["data"]["facts"].as_array().unwrap().iter().any(|row| row["fact_id"] == fact));
}

#[test]
fn manager_keystones_does_not_inherit_live_secret_grant() {
    let registry = EstateRegistry::new_inmemory();
    let estate = registry.default.clone();
    let coord = Arc::clone(&registry.coord);
    let dispatcher = Dispatcher::new(registry, "test", "1", "test", None);
    let mut ids = Vec::new();
    for subject in ["graph hub", "graph restricted target"] {
        let filed = result(dispatcher.handle(&request("moot_file_memory", json!({"content":subject, "subject":subject, "location":"notes", "wing":"private test", "sensitivity":"normal", "impatient":true}), false)).payload);
        assert_eq!(filed["isError"], false, "{filed}");
        ids.push(filed["structuredContent"]["data"]["memory_id"].as_str().unwrap().to_owned());
    }
    let link = result(dispatcher.handle(&request("moot_link_memories", json!({"from_id":ids[0],"to_id":ids[1],"relationship":"supports"}), false)).payload);
    assert_eq!(link["isError"], false, "{link}");
    let drawer = estate.store.get_drawer(&ids[1]).unwrap().unwrap();
    let storage = coord.lock().unwrap().migration_storage(&estate.handle).unwrap();
    storage.row_store().update("drawers", BTreeMap::from([
        ("adjectiveBitmap".to_owned(), TypedValue::Bitmap((drawer.adjective_bitmap & !(63 << 6)) | (AdjectiveSensitivity::Restricted.raw_value() << 6))),
    ]), &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(ids[1].clone()))).unwrap();
    dispatcher.sensitivity_ledger.grant_secret(i64::MAX - 1_800_000);
    assert!(dispatcher.sensitivity_ledger.is_secret_granted(0));
    let open = result(dispatcher.handle(&request("moot_lens_keystones", json!({"wing":"private test", "topK":"10"}), false)).payload);
    assert_eq!(open["isError"], false, "{open}");
    let row = open["structuredContent"]["data"]["keystones"].as_array().unwrap().iter().find(|row| row["id"] == ids[1]).expect("open lens must rank the restricted fixture");
    assert!(row["centrality"].is_number(), "{row}");
    assert!(row.get("subject").is_none(), "{row}");
    assert!(row.get("bestSpan").is_none(), "{row}");
    let manager = result(dispatcher.handle_authenticated(&request("moot_lens_keystones", json!({"wing":"private test", "topK":10}), true), &AuthenticatedLane::manager_session(&ManagerLaneCapability::issue())).expect("an id-bearing request is answered").payload);
    assert_eq!(manager["isError"], false, "{manager}");
    assert!(!manager["structuredContent"]["data"]["keystones"].as_array().unwrap().iter().any(|row| row["id"] == ids[1]));
}

#[test]
fn manager_get_does_not_inherit_live_secret_grant() {
    let (dispatcher, id) = restricted_fixture();
    let arguments = json!({"memory_id": id});
    let open = result(dispatcher.handle(&request("moot_memory_get", arguments.clone(), false)).payload);
    assert_eq!(open["isError"], false, "open lane must reach the restricted fixture: {open}");
    assert_eq!(open["structuredContent"]["data"]["memories"].as_array().unwrap().len(), 1);
    let manager = result(dispatcher.handle_authenticated(&request("moot_memory_get", arguments, true), &AuthenticatedLane::manager_session(&ManagerLaneCapability::issue())).expect("an id-bearing request is answered").payload);
    assert_eq!(manager["isError"], true);
    assert_eq!(manager["structuredContent"]["error"]["code"], "memory_not_found");
}

#[test]
fn manager_search_does_not_inherit_live_secret_grant() {
    let (dispatcher, id) = restricted_fixture();
    let arguments = json!({"query":"restricted lake path marker"});
    let open = result(dispatcher.handle(&request("moot_memory_search", arguments.clone(), false)).payload);
    assert_eq!(open["isError"], false, "{open}");
    assert!(open["structuredContent"]["data"]["results"].as_array().unwrap().iter().any(|row| row["memory_id"] == id), "open lane must find restricted fixture: {open}");
    let manager = result(dispatcher.handle_authenticated(&request("moot_memory_search", arguments, true), &AuthenticatedLane::manager_session(&ManagerLaneCapability::issue())).expect("an id-bearing request is answered").payload);
    assert_eq!(manager["isError"], false, "{manager}");
    assert!(!manager["structuredContent"]["data"]["results"].as_array().unwrap().iter().any(|row| row["memory_id"] == id));
}
