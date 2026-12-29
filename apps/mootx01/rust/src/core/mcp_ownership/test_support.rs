//! Fixtures for the MCP ownership tests: Claude Code and Codex plugin files in a scratch home.

use std::path::Path;

use serde_json::json;

// --- is_plugin_enabled / owns_connection ---

pub(super) fn write_settings(home: &Path, json_text: &str) {
    std::fs::create_dir_all(home.join(".claude")).unwrap();
    std::fs::write(home.join(".claude").join("settings.json"), json_text).unwrap();
}

pub(super) fn write_installed(home: &Path, plugin_id: &str) {
    let dir = home.join(".claude").join("plugins");
    std::fs::create_dir_all(&dir).unwrap();
    let body = json!({"version": 2, "plugins": {plugin_id: [{"scope": "user", "installPath": "x", "version": "1.0.15"}]}});
    std::fs::write(dir.join("installed_plugins.json"), body.to_string()).unwrap();
}

// --- plugin_owned_clients / owns_connection_for_client / owns_codex_connection ---

/// A Codex config that enables the plugin through its `[plugins."<id>"]`
/// table. Mirrors the Swift `CodexMemoryTests` fixture.
pub(super) const CODEX_ENABLED_CONFIG: &str = "[plugins.\"mootx01@mootx01\"]\nenabled = true\n";

/// Writes `~/.codex/config.toml` with `toml_text`.
pub(super) fn write_codex_config(home: &Path, toml_text: &str) {
    std::fs::create_dir_all(home.join(".codex")).unwrap();
    std::fs::write(home.join(".codex").join("config.toml"), toml_text).unwrap();
}

/// Writes the Codex package cache manifest
/// `~/.codex/plugins/cache/mootx01/mootx01/<version>/.codex-plugin/plugin.json`
/// with a string `version`. Codex ownership needs this manifest as well as
/// the enabled config, so the config alone does not count.
pub(super) fn write_codex_cache(home: &Path, version: &str) {
    let manifest_dir = home
        .join(".codex")
        .join("plugins")
        .join("cache")
        .join("mootx01")
        .join("mootx01")
        .join(version)
        .join(".codex-plugin");
    std::fs::create_dir_all(&manifest_dir).unwrap();
    let body = json!({"name": "mootx01", "version": version});
    std::fs::write(manifest_dir.join("plugin.json"), body.to_string()).unwrap();
}
