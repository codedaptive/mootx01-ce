// codechi:test rit
use crate::test_support::community::dispatch;
use crate::community::contract::{CommunityDispatch, CommunityProviderState};
use crate::community::review::CommunityReviewUnlock;
use locus_kit::adjectives::AdjectiveSensitivity;
use serde_json::json;
use uuid::Uuid;

#[test]
fn transfer_and_obsidian_route_without_coordinators() {
    let d = dispatch();
    let unlock = CommunityReviewUnlock::new(AdjectiveSensitivity::Normal, false);
    assert_eq!(d.dispatch("moot_community_transfer_export_scopes", &json!({}), &unlock).unwrap(), json!({
        "content":[{"type":"text","text":"{\"outcome\":\"failed\",\"reason\":\"daemon-blocked\"}"}],
        "structuredContent":{"outcome":"failed","reason":"daemon-blocked"}
    }));
    assert_eq!(d.dispatch("moot_community_obsidian_status", &json!({}), &unlock).unwrap(), json!({
        "content":[{"type":"text","text":"{\"reason\":\"daemon-blocked\",\"state\":\"blocked\"}"}],
        "structuredContent":{"state":"blocked","reason":"daemon-blocked"}
    }));
}

#[test]
fn identity_writes_uuids_lowercase_hyphenated() {
    let dispatch = CommunityDispatch::new(
        CommunityProviderState::new(
            Uuid::from_u128(0xABCDEF00_0000_4000_8000_0000000000AA),
            Uuid::from_u128(0xFEDCBA00_0000_4000_8000_0000000000BB),
        ),
        None,
    );
    let unlock = CommunityReviewUnlock::new(locus_kit::adjectives::AdjectiveSensitivity::Normal, false);
    let result = dispatch.dispatch("moot_community_contract_identity", &json!({}), &unlock).unwrap();
    assert_eq!(result["structuredContent"]["daemonInstanceID"], "abcdef00-0000-4000-8000-0000000000aa");
    assert_eq!(result["structuredContent"]["estateID"], "fedcba00-0000-4000-8000-0000000000bb");
}

#[test]
fn a1b_c2_unknown_community_method_fails() {
    let error = dispatch().dispatch("moot_community_nonexistent_tool", &json!({}), &CommunityReviewUnlock::new(AdjectiveSensitivity::Normal, false)).unwrap_err();
    assert_eq!((error.code, error.message.as_str(), error.data), (-32601, "Method not found: moot_community_nonexistent_tool", None));
}

#[test]
fn a1b_c3_identity_extra_arguments_fail_closed() {
    let error = dispatch().dispatch("moot_community_contract_identity", &json!({"unexpected_key":"value"}), &CommunityReviewUnlock::new(AdjectiveSensitivity::Normal, false)).unwrap_err();
    assert_eq!((error.code, error.message.as_str(), error.data), (-32602, "moot_community_contract_identity takes no arguments", None));
}

#[test]
fn community_identity_accepts_non_object_arguments() {
    for args in [json!(null), json!([]), json!("hello")] {
        assert_eq!(dispatch().dispatch("moot_community_contract_identity", &args, &CommunityReviewUnlock::new(AdjectiveSensitivity::Normal, false)).unwrap()["structuredContent"]["estateID"], "10000000-0000-0000-0000-000000000002");
    }
}

#[test]
fn community_estate_arguments_return_exact_errors_before_lifecycle() {
    let d = dispatch();
    let cases = [
        ("inspect", json!(null), "moot_community_estate_inspect: arguments must be an empty object"),
        ("inspect", json!({"extra":1}), "moot_community_estate_inspect: unexpected argument field(s): extra"),
        ("create", json!(null), "moot_community_estate_create: arguments must be an object"),
        ("create", json!({"extra":1}), "moot_community_estate_create: unknown argument field 'extra'"),
        ("create", json!({}), "moot_community_estate_create: 'name' must be a non-empty string"),
        ("open", json!({}), "moot_community_estate_open: 'estateID' must be a valid UUID string"),
        ("migrate", json!({}), "moot_community_estate_migrate: 'planID' must be a valid UUID string"),
        ("recover", json!({}), "moot_community_estate_recover: 'choiceID' must be a non-empty string"),
        ("cancel", json!({}), "moot_community_estate_cancel: 'operationID' must be a valid UUID string"),
    ];
    for (tool, args, message) in cases {
        let error = d.dispatch(&format!("moot_community_estate_{tool}"), &args, &CommunityReviewUnlock::new(AdjectiveSensitivity::Normal, false)).unwrap_err();
        assert_eq!((error.code, error.message.as_str(), error.data), (-32602, message, None));
    }
}

#[test]
fn community_missing_lifecycle_blocks_each_estate_tool() {
    let d = dispatch();
    for (tool, args) in [
        ("inspect", json!({})), ("create", json!({"name":"x"})),
        ("open", json!({"estateID":"10000000-0000-0000-0000-000000000002"})),
        ("migrate", json!({"planID":"10000000-0000-0000-0000-000000000002"})),
        ("recover", json!({"choiceID":"restore-last-good"})),
        ("cancel", json!({"operationID":"10000000-0000-0000-0000-000000000002"})),
    ] {
        let result = d.dispatch(&format!("moot_community_estate_{tool}"), &args, &CommunityReviewUnlock::new(AdjectiveSensitivity::Normal, false)).unwrap();
        assert_eq!(result["structuredContent"], json!({"state":"blocked","reason":"daemon-blocked"}));
        assert_eq!(result["content"][0]["text"], "{\"reason\":\"daemon-blocked\",\"state\":\"blocked\"}");
    }
}
