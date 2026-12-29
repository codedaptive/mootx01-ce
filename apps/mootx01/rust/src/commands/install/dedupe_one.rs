use std::path::{Path, PathBuf};

use crate::cli::Location;
use crate::core::clients::{ConfigFormat, McpClient, SERVER_NAME};
use crate::core::merge;

/// Resolve the same config path `install_one` would target (respecting
/// `--location local` for Claude Code) and dedupe JSON-format clients.
/// Other formats, including Codex TOML, are not install-time dedupe targets;
/// Codex registration performs its own ownership-aware cleanup.
pub(super) fn dedupe_one(
    client: &McpClient,
    home: &Path,
    location: Location,
) -> Result<merge::JsonOwnershipOutcome, merge::MergeError> {
    let Some(mut config) = client.config_path(home) else {
        return Ok(merge::JsonOwnershipOutcome::NotPresent);
    };
    if location == Location::Local && client.id == "claude-code" {
        config = PathBuf::from(".mcp.json");
    }
    if client.format != ConfigFormat::Json {
        return Ok(merge::JsonOwnershipOutcome::NotPresent);
    }
    merge::dedupe_direct_entry(&config, client.json_servers_key(), SERVER_NAME)
}
