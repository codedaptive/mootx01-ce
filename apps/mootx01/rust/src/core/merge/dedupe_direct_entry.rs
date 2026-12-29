//! Install-time dedupe of a direct entry a plugin already owns.

use std::path::Path;

use crate::core::depth::backup_existing;
use super::classify_existing_json_entry::classify_existing_json_entry;
use super::json_ownership_outcome::JsonOwnershipOutcome;
use super::merge_error::MergeError;
use super::remove_from_json_config::remove_from_json_config;

/// install-time dedupe when a client's plugin already owns the
/// connection. Skips writing a competing direct entry (the caller never
/// calls `merge_into_json_config` in that case) and cleans up any direct
/// entry a PRIOR install wrote — but only when `OursDefault`.
pub fn dedupe_direct_entry(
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
            remove_from_json_config(path, servers_key, server_name)?;
            Ok(JsonOwnershipOutcome::Removed)
        }
    }
}
