//! `grant`: merge the allow-all permission entries into `settings.json`.

use std::path::Path;

use crate::core::merge::MergeError;

use super::authorized_names_owned::authorized_names_owned;
use super::prefixes::ALL_PREFIXES;
use super::read_settings::read_settings;
use super::write_settings::write_settings;

/// Merge the permission entries into `settings.json` additively. Creates the
/// file (and parents) when absent. Writes BOTH namespace prefixes for each
/// tool (see the `permissions` module doc comment), since one namespace's rule matches
/// no calls made through the other connection. Returns the number of entries
/// added (both namespaces combined).
pub fn grant(settings_path: &Path) -> Result<usize, MergeError> {
    let mut root = read_settings(settings_path)?;
    let obj = root.as_object_mut().expect("root object");
    let perms = obj
        .entry("permissions")
        .or_insert_with(|| serde_json::json!({}));
    if !perms.is_object() {
        return Err(MergeError::MalformedConfig {
            path: settings_path.to_path_buf(),
            detail: "'permissions' exists but is not an object; refusing to overwrite it.".into(),
        });
    }
    let allow = perms
        .as_object_mut()
        .unwrap()
        .entry("allow")
        .or_insert_with(|| serde_json::json!([]));
    let Some(arr) = allow.as_array_mut() else {
        return Err(MergeError::MalformedConfig {
            path: settings_path.to_path_buf(),
            detail: "'permissions.allow' exists but is not an array; refusing to overwrite it."
                .into(),
        });
    };
    let existing: std::collections::HashSet<String> = arr
        .iter()
        .filter_map(|v| v.as_str().map(String::from))
        .collect();
    let mut added = 0;
    let list = aria_mcp::tool_list::build_tool_list();
    let raw_names: Vec<String> = list
        .as_array()
        .map(|tools| {
            tools
                .iter()
                .filter_map(|t| t.get("name").and_then(|n| n.as_str()))
                .map(String::from)
                .collect()
        })
        .unwrap_or_default();
    // Defensive floor: retired tool names must not be granted even if the
    // linked projection somehow re-introduces them (mirrors Swift's
    // authorizedToolNames call in merge, PermissionsWriter.swift:492).
    let names = authorized_names_owned(raw_names);
    for name in &names {
        for prefix in ALL_PREFIXES {
            let entry = format!("{prefix}{name}");
            if !existing.contains(&entry) {
                arr.push(serde_json::Value::String(entry));
                added += 1;
            }
        }
    }
    if added > 0 {
        write_settings(settings_path, &root)?;
    }
    Ok(added)
}

#[cfg(test)]
#[path = "grant_tests.rs"]
mod tests;
