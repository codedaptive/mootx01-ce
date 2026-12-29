// installed_share/models_dir.rs — the installed models directory.

use super::share_dir;
use std::path::{Path, PathBuf};

/// The installed models directory, `<share>/models`, where the install
/// routine places the required models; the list of them is
/// `distribution/required-models.tsv`.
pub fn models_dir(executable: &Path) -> PathBuf {
    share_dir(executable).join("models")
}
