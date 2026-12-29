//! commands/required_models/asset_url.rs — a package's release asset URL.

use super::Package;

/// The release asset's URL: `https://github.com/<repo>/releases/download/<tag>/<asset>`.
pub fn asset_url(package: &Package, repo: &str) -> String {
    format!("https://github.com/{repo}/releases/download/{}/{}", package.release_tag, package.asset)
}
