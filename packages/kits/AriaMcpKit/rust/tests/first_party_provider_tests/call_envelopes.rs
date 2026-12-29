// codechi:test rit
//! The v2 success and refusal envelopes of admitted provider calls.

use aria_mcp::community_handler::{AuthenticatedLane, ManagerLaneCapability};
use serving_lib::ResponsePayload;
use serde_json::json;

use super::support::*;

#[test]
fn file_memory_returns_the_v2_success_envelope() {
    let response = call(&dispatcher(), &AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing()), json!({"name":"moot_file_memory","first_party_provider":tuple("1.3.0", DIGEST),"arguments":{"content":"The lake path is on the north side.","subject":"Lake path","location":"field notes"}}));
    let ResponsePayload::Result(result) = response else { panic!("file must return a result") };
    let result = serving_lib::to_sj(result);
    assert_eq!(result["isError"], false, "{result}");
    assert!(result["content"].as_array().unwrap().len() > 0);
    assert_eq!(result["structuredContent"]["surface_version"], "v2");
    assert_eq!(result["structuredContent"]["tool"], "moot_file_memory");
    assert!(result["structuredContent"]["data"]["memory_id"].is_string());
    let meta = result["structuredContent"]["meta"].as_object().unwrap();
    assert_eq!(meta["effect"], "write");
    assert!(!meta.contains_key("build_id"));
    assert!(!meta.contains_key("capability_digest"));
}

#[test]
fn missing_memory_get_refusal_has_provider_meta() {
    let response = call(&dispatcher(), &AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing()), json!({"name":"moot_memory_get","first_party_provider":tuple("1.3.0", DIGEST),"arguments":{"memory_id":"11111111-2222-3333-4444-555555555555"}}));
    let ResponsePayload::Result(result) = response else { panic!("get must return a refusal envelope") };
    let result = serving_lib::to_sj(result);
    assert_eq!(result["isError"], true);
    assert_eq!(result["structuredContent"]["surface_version"], "v2");
    assert_eq!(result["structuredContent"]["tool"], "moot_memory_get");
    assert_eq!(result["structuredContent"]["error"]["code"], "memory_not_found");
    assert_eq!(result["structuredContent"]["meta"], json!({"build_id":"1.3.0","capability_digest":DIGEST,"effect":"read","completeness":"incomplete"}));
}
