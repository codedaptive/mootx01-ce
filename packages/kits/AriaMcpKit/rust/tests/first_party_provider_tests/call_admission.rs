// codechi:test rit
//! Admission and argument-grammar refusals of authenticated provider calls,
//! for the current and older compatibility tuples.

use aria_mcp::community_handler::{AuthenticatedLane, ManagerLaneCapability};
use aria_mcp::first_party_provider::validate_arguments;
use serving_lib::ResponsePayload;
use serde_json::json;

use super::support::*;

#[test]
fn first_party_catalog_refuses_non_hyphenated_uuid_spellings() {
    for (input, accepted) in [
        ("67e5504410b1426f9247bb680e5fe0c8", false),
        ("{67e55044-10b1-426f-9247-bb680e5fe0c8}", false),
        ("urn:uuid:67e55044-10b1-426f-9247-bb680e5fe0c8", false),
        ("67e55044-10b1-426f-9247-bb680e5fe0c\u{FF18}", false),
        ("67e55044-10b1-426f-9247-bb680e5fe0c8\u{0}trailing", false),
        ("67E55044-10B1-426F-9247-BB680E5FE0C8", true),
    ] {
        let arguments = json!({"memory_id": input});
        let result = validate_arguments("moot_withdraw_memory", arguments.as_object().unwrap(), "1.3.0");
        if accepted {
            assert!(result.is_ok(), "UUID input {input:?}: {result:?}");
        } else {
            let error = match result {
                Err(error) => error,
                Ok(()) => panic!("Expected UUID refusal for {input:?}"),
            };
            assert_eq!(error.code, -32602, "UUID input {input:?}");
            assert_eq!(error.data, Some(json!({
                "code": "invalid_argument", "path": "$.memory_id",
                "message": "Argument 'memory_id' must be a UUID string.",
                "correction": "Provide a valid UUID; accepted input casing is normalized on output."
            })), "UUID input {input:?}");
        }
    }
}

#[test]
fn provider_call_requires_compatibility() {
    let dispatcher = dispatcher();
    let lane = AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing());
    for compatibility in [None, Some(json!(null)), Some(json!({})), Some(tuple("1.3.0", "wrong"))] {
        let mut params = json!({"name":"moot_memory_list","arguments":{"wing":"main"}});
        if let Some(value) = compatibility { params["first_party_provider"] = value; }
        let ResponsePayload::Error(error) = call(&dispatcher, &lane, params) else { panic!("expected admission refusal") };
        assert_eq!(error.code, -32602);
        assert_eq!(error.message, "stable FirstPartyProvider calls require a matching first_party_provider compatibility record");
    }
}

#[test]
fn schema_version_mismatch_is_refused_before_dispatch() {
    let response = call(&dispatcher(), &AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing()), json!({"name":"moot_memory_list","schema_version":"geniuslocus.x","first_party_provider":tuple("1.3.0", DIGEST),"arguments":{"wing":"main"}}));
    let ResponsePayload::Error(error) = response else { panic!("expected invalid schema") };
    assert_eq!(error.code, -32602);
    assert_eq!(error.message, "schema_version 'geniuslocus.x' not accepted by this server");
}

#[test]
fn schema_version_with_three_geniuslocus_components_reaches_provider_admission() {
    let response = call(&dispatcher(), &AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing()), json!({"name":"moot_memory_list","schema_version":"geniuslocus.memory_list.1","arguments":{"wing":"main"}}));
    let ResponsePayload::Error(error) = response else { panic!("expected provider admission refusal") };
    assert_eq!(error.code, -32602);
    assert_eq!(error.message, "stable FirstPartyProvider calls require a matching first_party_provider compatibility record");
}

#[test]
fn older_tuple_grammar_refusals_carry_exact_data() {
    let cases = [
        ("1.1.0", "moot_memory_list", json!({"wing":"main","filter":"exportable"}), json!({"code":"invalid_argument","path":"$.filter","message":"filter 'exportable' requires FirstPartyProvider 1.2.0","allowed":["missing_subject"],"correction":"Send contract_version 1.2.0 to use the exportable filter, or use 'missing_subject'."})),
        ("1.2.0", "moot_review_fact", json!({}), json!({"code":"invalid_argument","path":"$","message":"moot_review_fact requires FirstPartyProvider 1.3.0","correction":"Send contract_version 1.3.0 to call moot_review_fact."})),
        ("1.2.0", "moot_fact_search", json!({"filter":"accepted"}), json!({"code":"invalid_argument","path":"$.filter","message":"filter on moot_fact_search requires FirstPartyProvider 1.3.0","correction":"Send contract_version 1.3.0 to use the review-state filter."})),
    ];
    for (version, name, arguments, data) in cases {
        let error = validate_arguments(name, arguments.as_object().unwrap(), version).unwrap_err();
        assert_eq!(error.code, -32602);
        assert_eq!(error.message, data["message"].as_str().unwrap());
        assert_eq!(error.data, Some(data));
    }
}

#[test]
fn authenticated_calls_enforce_older_tuple_grammar() {
    let dispatcher = dispatcher();
    let lane = AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing());
    for (version, digest, name, arguments, data) in [
        ("1.1.0", "3cb6f168d86fc2c1dc0f5384f1ac5972c8c16d49ff08b32a862abaaab2d3a77e", "moot_memory_list", json!({"wing":"main","filter":"exportable"}), json!({"code":"invalid_argument","path":"$.filter","message":"filter 'exportable' requires FirstPartyProvider 1.2.0","allowed":["missing_subject"],"correction":"Send contract_version 1.2.0 to use the exportable filter, or use 'missing_subject'."})),
        ("1.2.0", "7c463881e3522eb5c6a5f9265b94508def5585c5b3060a092e95bc083ef06e06", "moot_review_fact", json!({}), json!({"code":"invalid_argument","path":"$","message":"moot_review_fact requires FirstPartyProvider 1.3.0","correction":"Send contract_version 1.3.0 to call moot_review_fact."})),
        ("1.2.0", "7c463881e3522eb5c6a5f9265b94508def5585c5b3060a092e95bc083ef06e06", "moot_fact_search", json!({"filter":"accepted"}), json!({"code":"invalid_argument","path":"$.filter","message":"filter on moot_fact_search requires FirstPartyProvider 1.3.0","correction":"Send contract_version 1.3.0 to use the review-state filter."})),
    ] {
        let response = call(&dispatcher, &lane, json!({"name":name,"arguments":arguments,"first_party_provider":tuple(version,digest)}));
        let ResponsePayload::Error(error) = response else { panic!("expected compatibility grammar refusal") };
        assert_eq!(error.code, -32602);
        assert_eq!(error.message, data["message"].as_str().unwrap());
        assert_eq!(error.data, Some(data));
    }
}

#[test]
fn older_tuple_non_object_arguments_are_refused() {
    let response = call(&dispatcher(), &AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing()), json!({"name":"moot_memory_list","first_party_provider":tuple("1.2.0", "7c463881e3522eb5c6a5f9265b94508def5585c5b3060a092e95bc083ef06e06"),"arguments":[]}));
    let ResponsePayload::Error(error) = response else { panic!("expected invalid arguments") };
    assert_eq!(error.code, -32602);
    assert_eq!(error.message, "tools/call arguments must be an object");
}

#[test]
fn current_tuple_requires_exactly_one_memory_identifier() {
    for arguments in [json!({}), json!({"id":"11111111-2222-3333-4444-555555555555","memory_id":"11111111-2222-3333-4444-555555555555"})] {
        let error = validate_arguments("moot_confirm_memory", arguments.as_object().unwrap(), "1.3.0").unwrap_err();
        assert_eq!(error.code, -32602);
        assert_eq!(error.data, Some(json!({"code":"conflicting_arguments","path":"$['id','memory_id']","message":"Provide exactly one of id, memory_id.","allowed":["id","memory_id"],"correction":"Remove the conflicting argument or provide one required argument."})));
    }
}

#[test]
fn current_tuple_refuses_undeclared_and_invalid_enum_arguments() {
    for (name, args, expected) in [
        ("moot_memory_list", json!({"wing":"main","surprise":true}), json!({"code":"invalid_argument","path":"$","message":"Undeclared argument(s) for moot_memory_list: surprise.","allowed":["cursor","filter","limit","room","wing"],"correction":"Remove the argument or use one of the declared keys."})),
        ("moot_fact_search", json!({"filter":"other"}), json!({"code":"invalid_argument","path":"$.filter","message":"Argument 'filter' is not one of the declared values.","allowed":["accepted","provisional"]})),
    ] {
        let error = validate_arguments(name, args.as_object().unwrap(), "1.3.0").unwrap_err();
        assert_eq!(error.code, -32602);
        assert_eq!(error.data, Some(expected));
    }
}
