//! Shared setup for the FirstPartyProvider tests: the capability digest, the
//! shared vector file, an in-memory dispatcher and manager-lane call helpers.

use aria_mcp::{
    community_handler::AuthenticatedLane,
    dispatcher::Dispatcher,
    estate_registry::EstateRegistry,
};
use serving_lib::{JSONRPCRequest, ResponsePayload};
use serde_json::{json, Value};

pub(super) const DIGEST: &str = "071b40ea4ca8c4f2df722d102e41ee643bc6c26a3bcdbb2b0a326a42f17c4e47";

pub(super) fn vectors() -> Value {
    serde_json::from_str(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../Tests/Conformance/first_party_provider_v1_vectors.json"))).unwrap()
}

pub(super) fn dispatcher() -> Dispatcher {
    Dispatcher::new(EstateRegistry::new_inmemory(), "test", "1", "test", None)
}

pub(super) fn request(method: &str, params: Value) -> JSONRPCRequest {
    JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(json!({"jsonrpc":"2.0", "id":1, "method":method, "params":params})).unwrap()).unwrap()
}

pub(super) fn call(dispatcher: &Dispatcher, lane: &AuthenticatedLane, params: Value) -> ResponsePayload {
    dispatcher.handle_authenticated(&request("tools/call", params), lane).expect("an id-bearing request is answered").payload
}

pub(super) fn tuple(version: &str, digest: &str) -> Value {
    json!({"contract_version":version,"aria_supported_version":"v2","capability_digest":digest})
}

pub(super) fn vector_arguments(name: &str) -> Value {
    vectors()["operations"].as_array().unwrap().iter()
        .find(|operation| operation["name"] == name).unwrap()["arguments"].clone()
}

pub(super) fn manager_result(dispatcher: &Dispatcher, lane: &AuthenticatedLane, name: &str, arguments: Value) -> Value {
    let response = call(dispatcher, lane, json!({"name":name, "arguments":arguments, "first_party_provider":tuple("1.3.0", DIGEST)}));
    let ResponsePayload::Result(result) = response else { panic!("{name} must return a tool result: {response:?}") };
    let result = serving_lib::to_sj(result);
    assert_eq!(result["structuredContent"]["surface_version"], "v2", "{name}: {result}");
    assert_eq!(result["structuredContent"]["tool"], name, "{result}");
    result
}

pub(super) fn success(dispatcher: &Dispatcher, lane: &AuthenticatedLane, name: &str, arguments: Value) -> Value {
    let result = manager_result(dispatcher, lane, name, arguments);
    assert_eq!(result["isError"], false, "{name}: {result}");
    result["structuredContent"]["data"].clone()
}

pub(super) fn open_call(dispatcher: &Dispatcher, name: &str, arguments: Value) -> Value {
    let response = dispatcher.handle(&request("tools/call", json!({"name":name,"arguments":arguments})));
    let ResponsePayload::Result(result) = response.payload else { panic!("{name} must return a result") };
    let result = serving_lib::to_sj(result);
    assert_eq!(result["isError"], false, "{name}: {result}");
    result["structuredContent"]["data"].clone()
}

pub(super) fn seed_memory(dispatcher: &Dispatcher, subject: &str, wing: &str) -> String {
    open_call(dispatcher, "moot_file_memory", json!({"content":format!("{subject} lake path"), "subject":subject, "location":"field notes", "wing":wing, "exportability":"public", "impatient":true}))["memory_id"].as_str().unwrap().to_owned()
}

pub(super) fn seed_fact(dispatcher: &Dispatcher, subject: &str) -> String {
    open_call(dispatcher, "moot_file_fact", json!({"subject":subject, "predicate":"is", "object":"north"}))["fact_id"].as_str().unwrap().to_owned()
}
