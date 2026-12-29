//! `is_plugin_enabled`: whether Claude Code's settings enable the plugin.

use std::path::Path;

use serde_json::Value;

/// Returns `true` when `plugin_id` is enabled in `~/.claude/settings.json`'s
/// `enabledPlugins` map.
///
/// Claude Code tracks installation and enablement SEPARATELY:
/// `installed_plugins.json` records what is present; `settings.json` carries
/// `"enabledPlugins": {"<id>": true/false, ...}` recording what is actually
/// active. An installed-but-disabled plugin does NOT own the MCP
/// connection — treating "installed" alone as "owns the connection" would
/// make `mootx01 install` silently strip the client's only working direct
/// entry out from under it, leaving no connection at all.
///
/// Fails CLOSED toward "not enabled": an absent file, absent
/// `enabledPlugins` key, absent entry for `plugin_id`, or any decode
/// failure all return `false` — the safer direction, since the caller uses
/// this to decide whether to skip/remove the direct entry, and keeping a
/// redundant direct entry is far less harmful than removing the client's
/// only connection.
///
/// SAFETY: tests must inject a sandbox `home`, never the real `~/.claude`.
pub fn is_plugin_enabled(plugin_id: &str, home: &Path) -> bool {
    let path = home.join(".claude").join("settings.json");
    let Ok(bytes) = std::fs::read(&path) else {
        return false;
    };
    let lossy = String::from_utf8_lossy(&bytes);
    let Ok(root) = serde_json::from_str::<Value>(&lossy) else {
        return false;
    };
    root.get("enabledPlugins")
        .and_then(|e| e.get(plugin_id))
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
}

#[cfg(test)]
#[path = "is_plugin_enabled_tests.rs"]
mod tests;
