// installed_share/configured_model_dir.rs — one configured model directory.

use super::configured_models_dir;
use std::path::{Path, PathBuf};

/// One configured model directory, `<configuration dir>/models/<id>`.
pub fn configured_model_dir(model_id: &str, configuration_dir: &Path) -> PathBuf {
    configured_models_dir(configuration_dir).join(model_id)
}
