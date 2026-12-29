//! Removes the mootx01 entry from a JSON config.

use std::path::Path;

use super::merge_error::MergeError;
use super::read_json_root::read_json_root;
use super::write_json::write_json;

/// Remove `<servers_key>.<server_name>` from a JSON config. Absent file or
/// absent entry is a no-op. Returns true when an entry was removed.
pub fn remove_from_json_config(
    path: &Path,
    servers_key: &str,
    server_name: &str,
) -> Result<bool, MergeError> {
    if !path.exists() {
        return Ok(false);
    }
    let mut root = read_json_root(path)?;
    let removed = root
        .get_mut(servers_key)
        .and_then(|s| s.as_object_mut())
        .map(|s| s.remove(server_name).is_some())
        .unwrap_or(false);
    if removed {
        write_json(path, &root)?;
    }
    Ok(removed)
}

#[cfg(test)]
#[path = "remove_from_json_config_tests.rs"]
mod tests;
