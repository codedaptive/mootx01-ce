//! The direct stdio JSON entry for `mootx01 serve`.

use crate::core::clients::McpClient;

/// A direct stdio entry for `mootx01 serve`. This is selected explicitly by
/// `install --no-daemon`; it does not depend on the client's default resident
/// transport capability.
pub fn direct_stdio_entry_for(
    client: &McpClient,
    binary_path: &str,
    vault_off: bool,
) -> serde_json::Value {
    let environment = if vault_off {
        serde_json::json!({
            "MOOTX01_HTTP_PORT": "",
            "MOOTX01_VAULT": "0"
        })
    } else {
        serde_json::json!({ "MOOTX01_HTTP_PORT": "" })
    };
    if client.id == "opencode" {
        // OpenCode local MCP entries use a command vector and `environment`.
        serde_json::json!({
            "type": "local",
            "command": [binary_path, "serve"],
            "environment": environment
        })
    } else {
        serde_json::json!({
            "command": binary_path,
            "args": ["serve"],
            "env": environment
        })
    }
}

#[cfg(test)]
#[path = "direct_stdio_entry_for_tests.rs"]
mod tests;
