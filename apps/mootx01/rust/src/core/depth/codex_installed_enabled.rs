//! `codex_installed_enabled`: the plugin's registry state, as Codex reports it.

use super::CodexCliRunning;

/// Registry state comes from Codex, never a leftover materialized directory.
/// Outer None is a failed/invalid query; inner None means not installed.
pub fn codex_installed_enabled(cli: &dyn CodexCliRunning) -> Option<Option<bool>> {
    let output = cli.run(&["plugin", "list", "--json"])?;
    let root: serde_json::Value = serde_json::from_str(&output).ok()?;
    let installed = root.get("installed")?.as_array()?;
    for plugin in installed {
        if plugin.get("pluginId")?.as_str()? == "mootx01@mootx01" {
            if !plugin.get("installed")?.as_bool()? { return Some(None); }
            return Some(Some(plugin.get("enabled")?.as_bool()?));
        }
    }
    Some(None)
}
