// codechi:test rit
//! The provider's discovery record, descriptors, compatibility admission, and
//! its authenticated initialize and tools/list answers.

use aria_mcp::community_handler::{AuthenticatedLane, ManagerLaneCapability};
use aria_mcp::first_party_provider::{self, admitted_contract_version, validate_arguments};
use serving_lib::ResponsePayload;
use serde_json::json;

use super::support::*;

#[test]
fn discovery_is_the_five_key_contract_record() {
    let expected = json!({"provider":"FirstPartyProvider","contract_version":"1.3.0","aria_supported_version":"v2",
        "capabilities":["memory.capture","memory.read","memory.mutate","memory.connect","connection.read","fact.capture","fact.read","fact.review","fact.retire","journal.read","recall.precise","cognition.review","estate.inspect"],
        "capability_digest": DIGEST});
    assert_eq!(*first_party_provider::PROVIDER_NAME, "FirstPartyProvider");
    assert_eq!(*first_party_provider::CONTRACT_VERSION, "1.3.0");
    assert_eq!(*first_party_provider::SUPPORTED_ARIA_VERSION, "v2");
    assert_eq!(first_party_provider::discovery(), expected);
    assert_eq!(json!(first_party_provider::capabilities()), expected["capabilities"]);
    assert_eq!(first_party_provider::capability_digest(), DIGEST);
    assert_eq!(first_party_provider::compatibility(), tuple("1.3.0", DIGEST));
}

#[test]
fn descriptors_match_the_shared_vector() {
    let vector = vectors();
    let operations = vector["operations"].as_array().unwrap();
    let descriptors = first_party_provider::descriptors();
    assert_eq!(descriptors.len(), 28);
    assert_eq!(operations.len(), 28);
    for operation in operations {
        let descriptor = descriptors.iter().find(|descriptor| descriptor.public_name == operation["name"].as_str().unwrap()).unwrap();
        assert_eq!(descriptor.identity, operation["identity"].as_str().unwrap());
        assert_eq!(serde_json::to_value(descriptor.effect).unwrap(), operation["effect"]);
        assert_eq!(descriptor.input_schema["additionalProperties"], false);
        assert!(descriptor.projection.output_schema.is_object());
        validate_arguments(&descriptor.public_name, operation["arguments"].as_object().unwrap(), "1.3.0").unwrap();
    }
}

#[test]
fn admission_accepts_only_exact_compatibility_tuples() {
    for (version, digest) in [
        ("1.3.0", DIGEST),
        ("1.2.0", "7c463881e3522eb5c6a5f9265b94508def5585c5b3060a092e95bc083ef06e06"),
        ("1.1.0", "3cb6f168d86fc2c1dc0f5384f1ac5972c8c16d49ff08b32a862abaaab2d3a77e"),
        ("1.0.0", "88d682d7dd74754040b9a6ae5c81c9ddabcb830ee1fc0d0891e573edbebbfde7"),
    ] {
        let value = tuple(version, digest);
        assert_eq!(admitted_contract_version(value.as_object().unwrap()), Some(version));
        let mut extra = value.clone();
        extra["extra"] = json!(true);
        assert_eq!(admitted_contract_version(extra.as_object().unwrap()), None);
        let mut wrong = value;
        wrong["capability_digest"] = json!("wrong");
        assert_eq!(admitted_contract_version(wrong.as_object().unwrap()), None);
    }
    assert_eq!(admitted_contract_version(first_party_provider::discovery().as_object().unwrap()), None);
}

#[test]
fn authenticated_initialize_includes_discovery_without_wire_capability() {
    let response = dispatcher().handle_authenticated(&request("initialize", json!({})), &AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing()))
        .expect("an id-bearing request is answered");
    let ResponsePayload::Result(result) = response.payload else { panic!("initialize must succeed") };
    let result = serving_lib::to_sj(result);
    assert_eq!(result["serverInfo"]["first_party_provider"], vectors()["provider"]);
    assert!(!result.to_string().contains("authenticated-first-party"));
}

#[test]
fn authenticated_list_has_ordered_provider_schemas() {
    let response = dispatcher().handle_authenticated(&request("tools/list", json!({})), &AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing()))
        .expect("an id-bearing request is answered");
    let ResponsePayload::Result(result) = response.payload else { panic!("list must succeed") };
    let result = serving_lib::to_sj(result);
    let tools = result["tools"].as_array().unwrap();
    let vector = vectors();
    let mut operations: Vec<_> = vector["operations"].as_array().unwrap().iter().collect();
    operations.sort_by_key(|operation| operation["name"].as_str().unwrap());
    assert_eq!(tools.len(), 28);
    for (tool, operation) in tools.iter().zip(operations) {
        assert_eq!(tool["name"], operation["name"]);
        assert!(tool["description"].is_string());
        assert!(tool["inputSchema"].is_object());
        assert!(tool["outputSchema"].is_object());
        let expected = if operation["effect"] == "read" {
            json!({"readOnlyHint":true,"destructiveHint":false,"openWorldHint":false})
        } else {
            json!({"readOnlyHint":false,"destructiveHint":true,"openWorldHint":false})
        };
        assert_eq!(tool["annotations"], expected, "{}", tool["name"]);
    }
}
