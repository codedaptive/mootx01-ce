//! `installed_entry`: the plugin's first entry in `installed_plugins.json`.

use std::path::Path;

use serde_json::Value;

pub(crate) fn installed_entry(plugin_id: &str, home: &Path) -> Option<Value> {
    let path = home
        .join(".claude")
        .join("plugins")
        .join("installed_plugins.json");
    let bytes = std::fs::read(&path).ok()?;
    let lossy = String::from_utf8_lossy(&bytes);
    let root: Value = serde_json::from_str(&lossy).ok()?;
    root.get("plugins")?
        .get(plugin_id)?
        .as_array()?
        .first()
        .cloned()
}
