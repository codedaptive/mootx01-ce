// codechi:test zut
use super::ManagerLaneScope;
use serde_json::json;

fn admits(method: &str, name: Option<&str>) -> bool {
    let mut request = json!({"jsonrpc": "2.0", "id": 1, "method": method});
    if let Some(name) = name { request["params"] = json!({"name": name}); }
    ManagerLaneScope::admits(&request, |name| matches!(name, "moot_community_status" | "moot_community_capture" | "moot_community_capture_choices" | "moot_community_obsidian_sync"))
}

#[test] fn ping() { assert!(admits("ping", None)); }
#[test] fn hosted_estates() { assert!(admits("mootx01/host/hosted-estates", None)); }
#[test] fn community_tool() { assert!(admits("tools/call", Some("moot_community_status"))); }
#[test] fn provider_tool() {
    for name in ["moot_memory_search", "moot_lens_contradiction", "moot_fact_search", "moot_review_tunnel", "moot_review_fact", "moot_connection_proposals"] { assert!(admits("tools/call", Some(name)), "{name}"); }
}
#[test] fn refused_capture_tool() {
    for name in ["moot_community_capture", "moot_community_capture_choices"] { assert!(!admits("tools/call", Some(name)), "{name}"); }
}
#[test] fn tools_list() { assert!(!admits("tools/list", None)); }
#[test] fn initialize() { assert!(!admits("initialize", None)); }
#[test] fn tools_call_without_name() { assert!(!admits("tools/call", None)); }
#[test] fn unknown_tool() { assert!(!admits("tools/call", Some("unknown_tool"))); }
#[test] fn obsidian_community_tool_is_admitted() { assert!(admits("tools/call", Some("moot_community_obsidian_sync"))); }
