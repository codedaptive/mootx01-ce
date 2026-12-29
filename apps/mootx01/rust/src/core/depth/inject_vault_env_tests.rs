// codechi:test zut
use super::*;
use crate::core::clients;

/// Direct unit coverage of `inject_vault_env`'s shape check: a
/// synthetic command/stdio-shaped entry (the proxy-bridge fallback shape
/// — dead for every host reachable through `install_plugin` today) still
/// gets `MOOTX01_VAULT=0` injected; an HTTP-shaped entry does not.
#[test]
fn inject_vault_env_shape_check() {
    // Entries use PLUGIN_SERVER_NAME ("memory") as the key — inject_vault_env
    // looks up by clients::PLUGIN_SERVER_NAME; entries under other keys are untouched.
    let command_entry = r#"{"mcpServers":{"memory":{"command":"mootx01","args":["proxy"]}}}"#;
    let patched = inject_vault_env(".mcp.json", command_entry);
    let patched_json: serde_json::Value = serde_json::from_str(&patched).unwrap();
    assert_eq!(
        patched_json["mcpServers"][clients::PLUGIN_SERVER_NAME]["env"]["MOOTX01_VAULT"], "0",
        "a command-shaped entry must still get MOOTX01_VAULT=0 injected"
    );

    let http_entry = r#"{"mcpServers":{"memory":{"type":"http","url":"http://127.0.0.1:4242"}}}"#;
    let unchanged = inject_vault_env(".mcp.json", http_entry);
    let unchanged_json: serde_json::Value = serde_json::from_str(&unchanged).unwrap();
    assert!(
        unchanged_json["mcpServers"][clients::PLUGIN_SERVER_NAME].get("env").is_none(),
        "an HTTP-shaped entry must never gain an env block"
    );
}

/// inject_vault_env must leave non-JSON and metadata-only JSON files unchanged.
#[test]
fn inject_vault_env_skips_non_mcp_files() {
    // Non-JSON file.
    let md = "# SKILL.md\nsome content";
    assert_eq!(inject_vault_env("skills/mootx01-memory/SKILL.md", md), md);

    // JSON with no mcpServers key (plugin metadata).
    let meta = r#"{"name":"mootx01","version":"0.1.0"}"#;
    assert_eq!(inject_vault_env(".claude-plugin/plugin.json", meta), meta);
}
