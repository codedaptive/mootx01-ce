// codechi:test rit
use super::*;
use crate::core::merge::{entry_for, remove_from_json_config};
use super::super::test_support::{client, tmp};

#[test]
fn json_merge_creates_and_is_idempotent() {
    let dir = tmp("json");
    let p = dir.join("c.json");
    let e = entry_for(&client("claude-code"), "/b", "http://127.0.0.1:4242");
    merge_into_json_config(&p, "mcpServers", "mootx01", e.clone()).unwrap();
    let first = std::fs::read_to_string(&p).unwrap();
    merge_into_json_config(&p, "mcpServers", "mootx01", e).unwrap();
    assert_eq!(first, std::fs::read_to_string(&p).unwrap());
    let v: serde_json::Value = serde_json::from_str(&first).unwrap();
    assert_eq!(v["mcpServers"]["mootx01"]["type"], "http");
}

#[test]
fn json_merge_preserves_existing_servers_and_keys() {
    let dir = tmp("json-merge");
    let p = dir.join("c.json");
    std::fs::write(&p, br#"{"theme":"dark","mcpServers":{"other":{"command":"x"}}}"#).unwrap();
    merge_into_json_config(&p, "mcpServers", "mootx01", entry_for(&client("cursor"), "/b", "http://u")).unwrap();
    let v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
    assert_eq!(v["theme"], "dark");
    assert_eq!(v["mcpServers"]["other"]["command"], "x");
    assert_eq!(v["mcpServers"]["mootx01"]["url"], "http://u");
    assert!(v["mcpServers"]["mootx01"].get("type").is_none()); // cursor: bare url
}

#[test]
fn json_merge_tolerates_leading_utf8_bom() {
    // A BOM'd JSON config (Windows PowerShell 5.1 `Set-Content -Encoding
    // UTF8`) must merge, not get rejected as malformed. The rewrite also
    // drops the BOM so the file is clean afterward.
    let dir = tmp("json-bom");
    let p = dir.join("c.json");
    let mut bytes = vec![0xEF, 0xBB, 0xBF];
    bytes.extend_from_slice(br#"{"theme":"dark","mcpServers":{"other":{"command":"x"}}}"#);
    std::fs::write(&p, &bytes).unwrap();
    merge_into_json_config(&p, "mcpServers", "mootx01", entry_for(&client("cursor"), "/b", "http://u")).unwrap();
    let written = std::fs::read(&p).unwrap();
    assert_ne!(&written[..3], b"\xEF\xBB\xBF", "BOM should be gone after rewrite");
    let v: serde_json::Value = serde_json::from_slice(&written).unwrap();
    assert_eq!(v["theme"], "dark");
    assert_eq!(v["mcpServers"]["other"]["command"], "x");
    assert_eq!(v["mcpServers"]["mootx01"]["url"], "http://u");
}

#[test]
fn json_merge_refuses_non_json_content() {
    let dir = tmp("json-bad");
    let p = dir.join("c.json");
    std::fs::write(&p, b"model = \"o3\"\n").unwrap();
    let err = merge_into_json_config(&p, "mcpServers", "mootx01", serde_json::json!({})).unwrap_err();
    assert!(matches!(err, MergeError::MalformedConfig { .. }));
}

// --- opencode (top-level `mcp` key, type:"remote") ---

#[test]
fn opencode_uses_mcp_key_and_remote_type() {
    let dir = tmp("opencode-key");
    let p = dir.join("opencode.jsonc");
    std::fs::write(&p, br#"{"$schema": "https://opencode.ai/config.json"}"#).unwrap();
    let clients = crate::core::clients::supported();
    let oc = clients.iter().find(|c| c.id == "opencode").unwrap();
    let entry = entry_for(oc, "/bin/mootx01", "http://127.0.0.1:4242");
    merge_into_json_config(&p, oc.json_servers_key(), "mootx01", entry).unwrap();
    let v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
    assert!(v.get("mcpServers").is_none());
    assert_eq!(v["mcp"]["mootx01"]["type"], "remote");
    assert_eq!(v["mcp"]["mootx01"]["url"], "http://127.0.0.1:4242");
    assert_eq!(v["$schema"], "https://opencode.ai/config.json");
    assert!(remove_from_json_config(&p, oc.json_servers_key(), "mootx01").unwrap());
    let v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
    assert!(v["mcp"].as_object().unwrap().is_empty());
}
