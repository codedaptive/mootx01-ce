use std::path::{Path, PathBuf};

use model_runtime_kit::{ModelPackageDescriptor, RuntimeFailure};

/// The path of the one asset whose file name ends with `suffix` (a suffix that
/// starts with `.`) or equals it; `AssetMismatch` when none or several match.
pub(crate) fn find_asset(
    descriptor: &ModelPackageDescriptor,
    suffix: &str,
) -> Result<PathBuf, RuntimeFailure> {
    // Configuration names must match exactly: tokenizer_config.json is not
    // config.json. Reject ambiguous packages rather than depend on file order.
    let mut matches = descriptor.assets.iter().filter(|asset| {
        let path = Path::new(&asset.path);
        let name = path.file_name().and_then(|name| name.to_str()).unwrap_or("");
        if suffix.starts_with('.') {
            name.ends_with(suffix)
        } else {
            name == suffix
        }
    });
    let asset = matches.next().ok_or(RuntimeFailure::AssetMismatch)?;
    if matches.next().is_some() {
        return Err(RuntimeFailure::AssetMismatch);
    }
    Ok(PathBuf::from(&asset.path))
}
