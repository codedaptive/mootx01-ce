//! The JSON entry for a client's transport (mirrors Swift mergeIntoJSONConfig's entry builder).

use crate::core::clients::McpClient;

/// The JSON entry for this client's transport.
///   supports_local_http → {"type":"http","url":daemon_url} or {"url":daemon_url}
///   use_proxy_bridge    → {"command":binary,"args":["proxy"],"env":{}}
///   headless stdio      → {"command":binary,"args":[],"env":{}}
pub fn entry_for(client: &McpClient, binary_path: &str, daemon_url: &str) -> serde_json::Value {
    if client.id == "opencode" {
        // Schema-verified (https://opencode.ai/config.json, McpRemoteConfig):
        // remote servers are { "type": "remote", "url": … } under the
        // top-level "mcp" key — not the mcpServers/"http" convention.
        serde_json::json!({ "type": "remote", "url": daemon_url })
    } else if client.supports_local_http {
        if client.http_entry_includes_type {
            serde_json::json!({ "type": "http", "url": daemon_url })
        } else {
            serde_json::json!({ "url": daemon_url })
        }
    } else if client.use_proxy_bridge {
        serde_json::json!({
            "command": binary_path,
            "args": ["proxy"],
            "env": {}
        })
    } else {
        serde_json::json!({ "command": binary_path, "args": [], "env": {} })
    }
}

#[cfg(test)]
#[path = "entry_for_tests.rs"]
mod tests;
