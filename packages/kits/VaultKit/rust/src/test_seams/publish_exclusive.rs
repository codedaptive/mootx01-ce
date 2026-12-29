//! `publish_exclusive_with`: the exchange export's exclusive publish over a
//! test's own link function, for the integration tests.

use std::path::Path;

use crate::error::VaultKitError;

/// Publish `stage` (holding `data`) at `path` through `link`, through the
/// crate's `publish_exclusive::publish_exclusive_with`.
pub fn publish_exclusive_with(
    data: &[u8],
    stage: &Path,
    path: &Path,
    link: &dyn Fn(&Path, &Path) -> std::io::Result<()>,
) -> Result<(), VaultKitError> {
    crate::publish_exclusive::publish_exclusive_with(data, stage, path, link)
}
