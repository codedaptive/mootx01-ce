//! `has_any_moot_entries`: whether a settings file already carries an entry of ours.

use std::path::Path;

use super::prefixes::{PLUGIN_PREFIX, PREFIX};
use super::read_settings::read_settings;

/// `true` if `settings_path` exists and already carries at least one
/// `PREFIX`/`PLUGIN_PREFIX` entry in any tier. Used to gate permission-
/// migration passes that should only ever CONVERGE an existing mootx01
/// Claude Code integration, never create one from nothing for a user who
/// never selected Claude Code as an install target.
pub fn has_any_moot_entries(settings_path: &Path) -> bool {
    let Ok(root) = read_settings(settings_path) else { return false };
    let Some(permissions) = root.get("permissions").and_then(|p| p.as_object()) else {
        return false;
    };
    for key in ["allow", "ask", "deny"] {
        let Some(list) = permissions.get(key).and_then(|v| v.as_array()) else { continue };
        if list
            .iter()
            .filter_map(|v| v.as_str())
            .any(|s| s.starts_with(PREFIX) || s.starts_with(PLUGIN_PREFIX))
        {
            return true;
        }
    }
    false
}

#[cfg(test)]
#[path = "has_any_moot_entries_tests.rs"]
mod tests;
