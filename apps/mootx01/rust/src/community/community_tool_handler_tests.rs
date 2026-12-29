use aria_mcp::community_handler::{CommunityToolHandler, FirstPartyRecallPolicy};
use locus_kit::adjectives::AdjectiveSensitivity;
use serde_json::json;
use uuid::Uuid;

use crate::community::contract::{CommunityDispatch, CommunityProviderState};
use crate::community::review::CommunityReviewUnlock;

fn community_dispatch() -> CommunityDispatch {
    CommunityDispatch::new(
        CommunityProviderState::new(
            Uuid::parse_str("11111111-1111-4111-8111-111111111111").unwrap(),
            Uuid::parse_str("22222222-2222-4222-8222-222222222222").unwrap(),
        ),
        None,
    )
}

#[test]
fn handler_recognizes_the_community_namespace() {
    let handler = community_dispatch();
    assert!(CommunityToolHandler::is_community_tool(&handler, "moot_community_contract_identity"));
    assert!(!CommunityToolHandler::is_community_tool(&handler, "moot_estate_ping"));
}

#[test]
fn handler_lists_specs_in_order_with_exact_wire_fields() {
    let handler = community_dispatch();
    let entries = handler.community_tool_list();
    let specs = handler.tool_specs();
    assert!(!specs.is_empty());
    assert_eq!(entries.len(), specs.len());
    for (entry, spec) in entries.iter().zip(specs) {
        assert_eq!(entry, &json!({
            "name": spec.name,
            "description": spec.description,
            "inputSchema": spec.input_schema,
            "outputSchema": spec.output_schema,
        }));
    }
}

#[test]
fn handler_dispatches_identity_like_the_inherent_dispatch() {
    let handler = community_dispatch();
    let arguments = json!({});
    let unlock = CommunityReviewUnlock::new(AdjectiveSensitivity::Elevated, false);
    let expected = handler.dispatch("moot_community_contract_identity", &arguments, &unlock).unwrap();
    let actual = CommunityToolHandler::dispatch(
        &handler,
        "moot_community_contract_identity",
        &arguments,
        FirstPartyRecallPolicy::NO_GRANT,
    ).unwrap();
    assert_eq!(actual, expected);
}
