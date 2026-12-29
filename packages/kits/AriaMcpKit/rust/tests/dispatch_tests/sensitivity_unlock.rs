// codechi:test zut
use aria_mcp::{
    tool_list::vault_enabled,
    v2::catalog::{selected_tools_for_registry, selected_registry_with_vault},
};

#[test]
fn recall_distilled_schema_has_no_ack_param() {
    let tools = selected_tools_for_registry(&selected_registry_with_vault(vault_enabled()));
    let arr = tools.as_array().expect("tool list must be array");
    let tool = arr.iter()
        .find(|t| t["name"].as_str() == Some("moot_recall_distilled"))
        .expect("moot_recall_distilled must appear in tools list");
    let props = &tool["inputSchema"]["properties"];
    assert!(
        props.as_object().expect("properties must be an object").get("ack").is_none(),
        "moot_recall_distilled schema must NOT have an 'ack' property; schema: {props:?}"
    );
    let desc = tool["description"].as_str().unwrap_or("");
    assert!(!desc.contains("CONTRACT CHANGE"),
        "description must carry no ceremony vocabulary; got: {desc:?}");
}
