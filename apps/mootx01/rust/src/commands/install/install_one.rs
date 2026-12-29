use std::path::{Path, PathBuf};

use crate::cli::Location;
use crate::core::clients::McpClient;
use crate::core::merge;

use super::install_one_with_transport;

/// Wire one client. Ok(Some(path)) = wired at path; Ok(None) = skipped with
/// its own message already printed.
pub(super) fn install_one(
    client: &McpClient,
    home: &Path,
    binary_path: &str,
    daemon_url: &str,
    location: Location,
) -> Result<Option<PathBuf>, merge::MergeError> {
    install_one_with_transport(
        client,
        home,
        binary_path,
        daemon_url,
        location,
        false,
        false,
    )
}
