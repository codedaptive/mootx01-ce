use std::path::{Path, PathBuf};

use crate::cli::Location;
use crate::core::clients::join_rel;

use super::{location_allows_global, location_allows_local};

pub(super) fn claude_settings_paths(home: &Path, location: Option<Location>) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if location_allows_global(location) {
        // join_rel produces native separators on every platform — backslash on
        // Windows, forward-slash on POSIX.
        paths.push(join_rel(home, ".claude/settings.json"));
    }
    if location_allows_local(location) {
        paths.push(PathBuf::from(".claude").join("settings.json"));
    }
    paths
}
