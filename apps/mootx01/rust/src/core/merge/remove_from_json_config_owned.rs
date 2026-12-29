//! Ownership-aware uninstall removal for JSON-format clients.

use std::path::Path;

use crate::core::depth::backup_existing;
use super::classify_existing_json_entry::classify_existing_json_entry;
use super::json_ownership_outcome::JsonOwnershipOutcome;
use super::merge_error::MergeError;
use super::remove_from_json_config::remove_from_json_config;

/// ownership-aware uninstall removal for JSON-format clients. A
/// `Foreign` entry (env override — e.g. a development rig) is reported and
/// left untouched rather than silently removed; only an `OursDefault` entry
/// is actually removed from the file.
pub fn remove_from_json_config_owned(
    path: &Path,
    servers_key: &str,
    server_name: &str,
) -> Result<JsonOwnershipOutcome, MergeError> {
    match classify_existing_json_entry(path, servers_key, server_name) {
        None => Ok(JsonOwnershipOutcome::NotPresent),
        Some(crate::core::mcp_ownership::McpEntryOwnership::Foreign(reason)) => {
            Ok(JsonOwnershipOutcome::RetainedForeign { reason, path: path.to_path_buf() })
        }
        Some(crate::core::mcp_ownership::McpEntryOwnership::OursDefault) => {
            backup_existing(path)?;
            let removed = remove_from_json_config(path, servers_key, server_name)?;
            Ok(if removed {
                JsonOwnershipOutcome::Removed
            } else {
                JsonOwnershipOutcome::NotPresent
            })
        }
    }
}
