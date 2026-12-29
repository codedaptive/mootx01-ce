use std::path::Path;

use crate::cli::Location;
use crate::core::clients::McpClient;

use super::{local_claude_code_wired, location_allows_global};

pub(super) fn wired_clients(
    registry: &[McpClient],
    home: &Path,
    project_dir: &Path,
    location: Option<Location>,
) -> Vec<McpClient> {
    registry
        .iter()
        .filter(|c| {
            (location_allows_global(location) && c.wired(home))
                || (c.id == "claude-code"
                    && location == Some(Location::Local)
                    && local_claude_code_wired(project_dir))
        })
        .cloned()
        .collect()
}
