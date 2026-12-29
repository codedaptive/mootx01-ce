// installed_share/model_search_dirs.rs — the directories searched for a model.

use super::{configured_model_dir, models_dir};
use std::path::{Path, PathBuf};

/// The model directories to search for `model_id`, in order: the configured
/// directory, then the installed share's (when an executable is known). The
/// caller checks each for the files its runtime needs and takes the first
/// that has them; none means the model is missing.
pub fn model_search_dirs(model_id: &str, configuration_dir: &Path, executable: Option<&Path>) -> Vec<PathBuf> {
    let mut dirs = vec![configured_model_dir(model_id, configuration_dir)];
    if let Some(executable) = executable {
        dirs.push(models_dir(executable).join(model_id));
    }
    dirs
}
