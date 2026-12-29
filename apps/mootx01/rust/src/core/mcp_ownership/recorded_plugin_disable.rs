//! `recorded_plugin_disable`: whether the user explicitly disabled the plugin.

use std::path::Path;

use serde_json::Value;

/// True only when `~/.claude/settings.json` records an EXPLICIT
/// `enabledPlugins[plugin_id] = false`. An absent file, absent map or absent
/// entry is not a recorded decision and reads `false` here — this answers
/// "did the user turn it off", not "is it on", which is `is_plugin_enabled`'s
/// question. The cache refresh reads this before it reinstalls and puts the
/// disable back afterwards.
pub fn recorded_plugin_disable(plugin_id: &str, home: &Path) -> bool {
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
        == Some(false)
}
