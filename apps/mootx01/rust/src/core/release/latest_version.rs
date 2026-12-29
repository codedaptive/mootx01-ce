//! The latest release version.

use super::latest_version_within::latest_version_within;
use super::release_error::ReleaseError;

/// Latest release version (leading `v` stripped) from the GitHub API.
pub fn latest_version() -> Result<String, ReleaseError> {
    latest_version_within(None)
}
