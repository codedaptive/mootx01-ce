use std::path::PathBuf;

use aria_mcp::community_handler::{CommunityToolHandler, FirstPartyRecallPolicy};
use serde_json::json;

use crate::community::served_community_handler::ServedCommunityHandler;

fn handler() -> ServedCommunityHandler {
    ServedCommunityHandler::new(
        PathBuf::from("/nonexistent/served-community-handler/layout"),
        PathBuf::from("/nonexistent/served-community-handler/estate.sqlite"),
    )
}

#[test]
fn unattached_handler_recognizes_only_the_community_namespace() {
    let handler = handler();

    assert!(handler.is_community_tool("moot_community_estate_inspect"));
    assert!(!handler.is_community_tool("moot_memory_search"));
}

#[test]
fn unattached_handler_lists_no_community_tools() {
    assert!(handler().community_tool_list().is_empty());
}

#[test]
fn unattached_handler_dispatch_returns_internal_error() {
    let error = handler()
        .dispatch(
            "moot_community_contract_identity",
            &json!({}),
            FirstPartyRecallPolicy::NO_GRANT,
        )
        .expect_err("dispatch without an attached estate must fail");

    assert_eq!(error.code, -32603);
    assert_eq!(error.message, "community estate not attached");
}
