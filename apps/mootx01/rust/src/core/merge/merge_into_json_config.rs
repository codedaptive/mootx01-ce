//! Merges the mootx01 entry into a JSON config.

use std::path::Path;

use super::merge_error::MergeError;
use super::read_json_root::read_json_root;
use super::write_json::write_json;

/// Merge `<servers_key>.<server_name> = entry` into a JSON config. Blank or
/// absent file starts from `{}`; existing non-JSON content is refused. The
/// servers key is per-client (`mcpServers` for most; opencode uses `mcp`).
pub fn merge_into_json_config(
    path: &Path,
    servers_key: &str,
    server_name: &str,
    entry: serde_json::Value,
) -> Result<(), MergeError> {
    let mut root = read_json_root(path)?;
    let obj = root.as_object_mut().expect("root is object by construction");
    let servers = obj
        .entry(servers_key)
        .or_insert_with(|| serde_json::json!({}));
    if !servers.is_object() {
        return Err(MergeError::MalformedConfig {
            path: path.to_path_buf(),
            detail: format!("'{servers_key}' exists but is not an object; refusing to overwrite it."),
        });
    }
    servers[server_name] = entry;
    write_json(path, &root)
}

#[cfg(test)]
#[path = "merge_into_json_config_tests.rs"]
mod tests;
