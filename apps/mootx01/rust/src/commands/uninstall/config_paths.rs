use std::path::{Path, PathBuf};

use crate::cli::Location;
use crate::core::clients::McpClient;

use super::{location_allows_global, location_allows_local};

pub(super) fn config_paths(client: &McpClient, home: &Path, location: Option<Location>) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if location_allows_global(location) {
        if let Some(config) = client.config_path(home) {
            paths.push(config);
        }
    }
    if client.id == "claude-code" && location_allows_local(location) {
        paths.push(PathBuf::from(".mcp.json"));
    }
    paths
}
