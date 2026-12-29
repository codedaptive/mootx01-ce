//! `is_codex_plugin_enabled`: whether Codex's config enables the plugin.

use std::path::Path;

/// Return whether Codex's quoted plugin table records `enabled = true`.
/// Missing or unreadable config, absent settings, and other values fail closed.
/// Both single- and double-quoted plugin IDs match Swift's `PluginDetector`.
pub fn is_codex_plugin_enabled(plugin_id: &str, home: &Path) -> bool {
    let Ok(content) = std::fs::read_to_string(home.join(".codex/config.toml")) else {
        return false;
    };
    let accepted = [
        format!("[plugins.\"{plugin_id}\"]"),
        format!("[plugins.'{plugin_id}']"),
    ];
    let mut in_table = false;
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            in_table = accepted.iter().any(|header| header == trimmed);
            continue;
        }
        if !in_table || trimmed.starts_with('#') {
            continue;
        }
        if let Some((key, value)) = trimmed.split_once('=') {
            if key.trim() == "enabled" {
                return value.trim() == "true";
            }
        }
    }
    false
}

#[cfg(test)]
#[path = "is_codex_plugin_enabled_tests.rs"]
mod tests;
