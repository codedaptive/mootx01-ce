//! `revoke`: remove every entry of ours, under all three prefixes, from every tier.

use std::path::Path;

use crate::core::merge::MergeError;

use super::prefixes::{LEGACY_PLUGIN_PREFIX, PLUGIN_PREFIX, PREFIX};
use super::read_settings::read_settings;
use super::write_settings::write_settings;

/// Remove every `mcp__mootx01__`, `mcp__plugin_mootx01_memory__`, and
/// `mcp__plugin_mootx01_mootx01__` (legacy plugin prefix) entry from
/// `permissions.allow` / `.ask` / `.deny`. Prefix-based, so tools renamed or
/// removed since being granted are cleaned too. The legacy prefix is stripped
/// here, so an upgrade on a machine that still holds allow/deny entries under
/// that prefix migrates them away rather than stranding them. Absent file is a
/// no-op. Returns the number removed.
pub fn revoke(settings_path: &Path) -> Result<usize, MergeError> {
    if !settings_path.exists() {
        return Ok(0);
    }
    let mut root = read_settings(settings_path)?;
    let mut removed = 0;
    // All prefixes to strip: current direct, current plugin, and the pre-v1.1.0
    // plugin prefix for migration (LEGACY_PLUGIN_PREFIX).
    let revoke_prefixes = [PREFIX, PLUGIN_PREFIX, LEGACY_PLUGIN_PREFIX];
    for key in ["allow", "ask", "deny"] {
        if let Some(arr) = root
            .get_mut("permissions")
            .and_then(|p| p.get_mut(key))
            .and_then(|a| a.as_array_mut())
        {
            let before = arr.len();
            arr.retain(|v| {
                v.as_str()
                    .map(|s| !revoke_prefixes.iter().any(|p| s.starts_with(p)))
                    .unwrap_or(true)
            });
            removed += before - arr.len();
        }
    }
    if removed > 0 {
        write_settings(settings_path, &root)?;
    }
    Ok(removed)
}

#[cfg(test)]
#[path = "revoke_tests.rs"]
mod tests;
