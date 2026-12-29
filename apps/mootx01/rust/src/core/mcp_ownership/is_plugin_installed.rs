//! `is_plugin_installed`: whether Claude Code records an installed entry for the plugin.

use std::path::Path;

use super::installed_entry;

/// Returns `true` when `plugin_id` (e.g. `"mootx01@mootx01"`) has at least
/// one installed entry in `~/.claude/plugins/installed_plugins.json`.
///
/// Shape (Claude Code, verified against a real installation):
/// `{"version":2,"plugins":{"<id>":[{"scope":"user","installPath":...,
/// "version":"1.0.11", ...}]}}`. Absence of the file, an empty entry array,
/// or any decode failure all mean "not installed" — the caller falls back
/// to normal direct wiring.
///
/// SAFETY: tests must inject a sandbox `home`, never the real `~/.claude`.
pub fn is_plugin_installed(plugin_id: &str, home: &Path) -> bool {
    installed_entry(plugin_id, home).is_some()
}

#[cfg(test)]
#[path = "is_plugin_installed_tests.rs"]
mod tests;
