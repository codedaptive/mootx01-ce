// installed_share/configured_models_dir.rs — the configured models directory.

use std::path::{Path, PathBuf};

/// The configured models directory, `<configuration dir>/models`, where
/// `mootx01 models install` places packages; it precedes the installed share.
pub fn configured_models_dir(configuration_dir: &Path) -> PathBuf {
    configuration_dir.join("models")
}
