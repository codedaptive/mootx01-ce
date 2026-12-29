//! `inject_vault_env`: add `MOOTX01_VAULT=0` to a command-shaped plugin MCP entry.

/// Inject
/// `"env": {"MOOTX01_VAULT": "0"}` on the `mcpServers.<PLUGIN_SERVER_NAME>`
/// entry of a plugin package's MCP manifest — this runs only over the files
/// `install_plugin` materialises, so the key is the plugin-package key
/// (`clients::PLUGIN_SERVER_NAME`), never the direct-entry
/// `clients::SERVER_NAME`. The two differ deliberately; see `core::clients`.
///
/// The patch applies ONLY when that entry is command/stdio-shaped
/// (carries a `command` key: the proxy-bridge fallback for a host whose
/// schema cannot express HTTP). An HTTP-shaped entry (`type`/`url`, no
/// `command`) is left untouched: the resident daemon is the actual MCP
/// server for HTTP transport, so client-side env on the entry is never read
/// by anything — the vault posture for HTTP hosts is carried entirely by
/// the daemon's own systemd/Task-Scheduler environment, wired independently
/// at daemon-registration time (`core::service::daemon_unit` /
/// `daemon_task_command`). Injecting a client-side env block there would be
/// pure noise — worse, it could read as "vault-off applied" when it did
/// nothing.
///
/// Also returns `contents` unchanged for non-`.json` files and JSON files
/// without an `mcpServers` block (plugin-metadata files: author/description
/// only).
///
/// On JSON parse failure the original content is returned unchanged so the
/// host tool can surface the error rather than silently dropping the file.
pub(super) fn inject_vault_env(rel: &str, contents: &str) -> String {
    // Fast-path: non-JSON files and JSON files without a server block.
    if !rel.ends_with(".json") || !contents.contains("\"mcpServers\"") {
        return contents.to_string();
    }
    let Ok(mut root) = serde_json::from_str::<serde_json::Value>(contents) else {
        // Unparseable embedded JSON is a build defect; return as-is.
        return contents.to_string();
    };
    if let Some(server) = root
        .get_mut("mcpServers")
        .and_then(|m| m.get_mut(crate::core::clients::PLUGIN_SERVER_NAME))
        .and_then(|v| v.as_object_mut())
    {
        // HTTP-shaped entry (no `command` key) — client-side env is inert;
        // skip it. Only command/stdio entries (the proxy bridge)
        // read their own env at all.
        if !server.contains_key("command") {
            return contents.to_string();
        }
        // Merge into an existing env block or create a new one.
        let env = server
            .entry("env")
            .or_insert_with(|| serde_json::Value::Object(serde_json::Map::new()));
        if let Some(env_map) = env.as_object_mut() {
            env_map.insert(
                "MOOTX01_VAULT".to_string(),
                serde_json::Value::String("0".to_string()),
            );
        }
    }
    match serde_json::to_string_pretty(&root) {
        Ok(s) => s + "\n",
        Err(_) => contents.to_string(),
    }
}

#[cfg(test)]
#[path = "inject_vault_env_tests.rs"]
mod tests;
