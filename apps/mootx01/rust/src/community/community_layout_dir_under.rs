//! `community_layout_dir_under`: where the community daemon's sidecars live
//! inside a given configuration directory.

use std::path::{Path, PathBuf};

use moot_product_identity::storage::COMMUNITY_DAEMON_FOLDER;

/// The `community-daemon` folder inside `configuration_directory`, beside
/// `estatecatalog.json`.
pub fn community_layout_dir_under(configuration_directory: &Path) -> PathBuf {
    configuration_directory.join(COMMUNITY_DAEMON_FOLDER)
}

#[cfg(test)]
#[path = "community_layout_dir_under_tests.rs"]
mod tests;
