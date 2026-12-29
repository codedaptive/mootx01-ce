// codechi:test zit
use std::collections::BTreeMap;

use aria_mcp::v2::capability_digest::registry_capability_digest;
use aria_mcp::v2::catalog::{selected_registry_with_vault, selected_tools_for_registry};
use serde_json::Value;

#[test]
fn aria_catalog_cutover_pin_vault_off_capability_digest() {
    assert_eq!(
        registry_capability_digest(&selected_registry_with_vault(false)),
        "afdeb268f74646f0e7fa3147fe1b0443f1ce4fce338942ea5be110d8479396eb"
    );
}

fn tools_by_name(tools: &Value) -> BTreeMap<String, Value> {
    tools
        .as_array()
        .unwrap()
        .iter()
        .map(|tool| (tool["name"].as_str().unwrap().to_owned(), tool.clone()))
        .collect()
}

#[test]
fn aria_catalog_cutover_pin_live_tools_list_matches_plugin_fixture() {
    let fixture_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(4)
        .unwrap()
        .join("distribution/plugin/tests/fixtures/rust_tools_list.json");
    let fixture: Value = serde_json::from_slice(&std::fs::read(fixture_path).unwrap()).unwrap();
    let expected = tools_by_name(&fixture["tools"]);
    let actual = tools_by_name(&selected_tools_for_registry(&selected_registry_with_vault(true)));
    assert_eq!(expected.len(), 93);
    let missing: Vec<_> = expected.keys().filter(|name| !actual.contains_key(*name)).collect();
    let extra: Vec<_> = actual.keys().filter(|name| !expected.contains_key(*name)).collect();
    let differing: Vec<_> = expected
        .iter()
        .filter(|(name, tool)| actual.get(*name).is_some_and(|live| live != *tool))
        .map(|(name, _)| name)
        .collect();
    assert!(
        missing.is_empty() && extra.is_empty() && differing.is_empty(),
        "missing {missing:?} extra {extra:?} differing {differing:?}"
    );
}
