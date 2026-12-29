use std::path::Path;

use crate::cli::Location;
use crate::core::clients::McpClient;

use super::config_paths;

pub(super) fn removed_paths(client: &McpClient, home: &Path, location: Option<Location>) -> Vec<String> {
    config_paths(client, home, location)
        .into_iter()
        .map(|p| p.display().to_string())
        .collect()
}
