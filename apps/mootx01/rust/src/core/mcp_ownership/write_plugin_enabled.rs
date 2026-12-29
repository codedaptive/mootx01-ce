//! `write_plugin_enabled`: record the plugin's enabled flag in Claude Code's settings.

use std::path::Path;

use serde_json::Value;

/// Write `enabledPlugins[plugin_id] = value` into `~/.claude/settings.json`,
/// keeping every other key. A settings file that exists but is not valid JSON
/// is left untouched (never overwrite a user's settings with an empty
/// document). Used by the cache refresh to restore a recorded disable after
/// `claude plugin install` enabled the plugin.
pub fn write_plugin_enabled(value: bool, plugin_id: &str, home: &Path) -> std::io::Result<()> {
    let claude_dir = home.join(".claude");
    let path = claude_dir.join("settings.json");
    let mut root = match std::fs::read(&path) {
        Ok(bytes) => match serde_json::from_slice::<Value>(&bytes) {
            Ok(Value::Object(map)) => Value::Object(map),
            _ => return Ok(()),
        },
        Err(_) => {
            std::fs::create_dir_all(&claude_dir)?;
            Value::Object(serde_json::Map::new())
        }
    };
    let enabled = root
        .as_object_mut()
        .expect("root is an object by construction")
        .entry("enabledPlugins")
        .or_insert_with(|| Value::Object(serde_json::Map::new()));
    if !enabled.is_object() {
        *enabled = Value::Object(serde_json::Map::new());
    }
    enabled
        .as_object_mut()
        .expect("enabledPlugins is an object by construction")
        .insert(plugin_id.to_string(), Value::Bool(value));
    let out = serde_json::to_string_pretty(&root).map_err(std::io::Error::other)?;
    std::fs::write(&path, out + "\n")
}
