//! tools/call helpers shared by the first-party lane tests (first_party_frozen_posture_tests.rs,
//! user_only_dereference_tests.rs): a call on the public or the first-party lane, and a filed memory.

use std::collections::BTreeMap;

use aria_mcp::{
    community_handler::AuthenticatedLane,
    first_party_provider,
};
use serving_lib::{JSONRPCRequest, JsonValue, ResponsePayload};
use serde_json::{json, Value};

use crate::test_support::SelectedV2Session;

pub(super) fn args(value: Value) -> BTreeMap<String, JsonValue> {
    serving_lib::JsonValue::try_from(value).ok().and_then(|value| value.as_object().cloned()).unwrap()
}

/// `name` with `arguments` as a first-party provider call through the authenticated `lane`,
/// or through the public lane when `lane` is `None`.
pub(super) fn call(session: &SelectedV2Session, lane: Option<&AuthenticatedLane>, name: &str, arguments: Value) -> Value {
    let Some(lane) = lane else { return session.call(name, &args(arguments)).unwrap() };
    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params":
        {"name": name, "arguments": arguments, "first_party_provider": first_party_provider::compatibility()}})).unwrap()).unwrap();
    let ResponsePayload::Result(result) = session.dispatcher.handle_authenticated(&request, lane).unwrap().payload else { panic!("{name}") };
    let result = serving_lib::to_sj(result);
    result
}

/// Files `content` (also its subject) at `location` on the public lane and returns its memory id.
pub(super) fn filed_memory(session: &SelectedV2Session, content: &str, location: &str) -> String {
    let filed = call(session, None, "moot_file_memory", json!({"content": content, "subject": content, "location": location, "impatient": true}));
    assert_eq!(filed["isError"], false, "{filed}");
    filed["structuredContent"]["data"]["memory_id"].as_str().unwrap().to_owned()
}
