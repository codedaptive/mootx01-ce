//! `codex_installed_version`: the highest cached Codex plugin manifest version.

use std::path::Path;

use serde_json::Value;

use super::compare_version_components::compare_version_components;

/// Return the highest manifest version in Codex's cache for `name@marketplace`.
/// Unreadable, malformed, or versionless manifests do not establish installation.
pub fn codex_installed_version(plugin_id: &str, home: &Path) -> Option<String> {
    // Swift split(maxSplits: 1) omits leading empty subsequences.
    let (name, marketplace) = plugin_id.trim_start_matches('@').split_once('@')?;
    if name.is_empty() || marketplace.is_empty() {
        return None;
    }
    let cache = home.join(".codex/plugins/cache").join(marketplace).join(name);
    let entries = std::fs::read_dir(cache).ok()?;
    let mut highest: Option<String> = None;
    for entry in entries.flatten() {
        // Swift enumerates with skipsHiddenFiles; hidden cache entries must
        // not establish ownership of the client's connection.
        if entry.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        // A shared marketplace may expose only Claude's discovery manifest.
        // Prefer the native Codex manifest, falling back when it has no
        // readable string version, just as Swift's PluginDetector does.
        for relative in [".codex-plugin/plugin.json", ".claude-plugin/plugin.json"] {
            let Ok(bytes) = std::fs::read(entry.path().join(relative)) else {
                continue;
            };
            let Ok(manifest) = serde_json::from_slice::<Value>(&bytes) else {
                continue;
            };
            let Some(version) = manifest.get("version").and_then(Value::as_str) else {
                continue;
            };
            if highest
                .as_deref()
                .map_or(true, |current| codex_version_greater_than(version, current))
            {
                highest = Some(version.to_owned());
            }
            break;
        }
    }
    highest
}

/// Codex cache ordering follows Swift's `PluginDetector.versionGreaterThan`.
fn codex_version_greater_than(a: &str, b: &str) -> bool {
    // Unlike the skew advisory, the detector keeps nonnumeric/overflowing
    // components as zero and breaks numeric ties with the complete string.
    // Swift Int is signed 64-bit, so larger leading components also become zero.
    let parts = |version: &str| -> Vec<u64> {
        version
            .split('.')
            .filter(|part| !part.is_empty())
            .map(|part| {
                part.chars()
                    .take_while(|c| c.is_ascii_digit())
                    .collect::<String>()
                    .parse::<u64>()
                    .ok()
                    .filter(|value| *value <= i64::MAX as u64)
                    .unwrap_or(0)
            })
            .collect()
    };
    let ordering = compare_version_components(&parts(a), &parts(b));
    ordering == std::cmp::Ordering::Greater || (ordering == std::cmp::Ordering::Equal && a > b)
}
