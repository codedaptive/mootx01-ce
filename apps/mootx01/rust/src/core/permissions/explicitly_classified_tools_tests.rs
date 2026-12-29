// codechi:test rit
use super::*;

/// Coverage: the tier table must be
/// exhaustive over the REAL tool inventory (reachable live here, because
/// this crate depends on aria_mcp directly),
/// so a future tool addition fails this test instead of silently
/// landing in Ask unnoticed.
#[test]
fn classification_table_is_exhaustive_over_the_real_tool_inventory() {
    let list = aria_mcp::tool_list::build_tool_list();
    let real_tools: std::collections::HashSet<String> = list
        .as_array()
        .map(|tools| {
            tools
                .iter()
                .filter_map(|t| t.get("name").and_then(|n| n.as_str()))
                .map(String::from)
                .collect()
        })
        .unwrap_or_default();
    assert!(!real_tools.is_empty(), "the live tool inventory must not be empty");

    let classified = explicitly_classified_tools();
    let untriaged: Vec<&String> = real_tools.iter().filter(|t| !classified.contains(t.as_str())).collect();
    assert!(untriaged.is_empty(), "real tool(s) with no explicit tier classification: {untriaged:?}");

    let stale: Vec<&&str> = classified
        .iter()
        .filter(|c| !real_tools.contains(**c))
        .collect();
    assert!(stale.is_empty(), "classification table names tool(s) no longer in the real surface: {stale:?}");
}
