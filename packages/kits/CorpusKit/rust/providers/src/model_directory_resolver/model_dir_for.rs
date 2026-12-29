use std::path::{Path, PathBuf};

use moot_product_identity::installed_share;

use super::verified::verified;

/// Locate the encoder model directory for `model_id`.
///
/// `data_dir` is the mootx01 configuration directory (search slot 1,
/// `<data_dir>/models/<model_id>`).
///
/// Returns `Some(PathBuf)` pointing to the verified directory, or `None` when
/// no complete file set for the model is present (either runtime's) or its
/// vocab.txt sha256 does not match. Absence is
/// silent (the normal condition when no model is installed); sha256 mismatch logs one line
/// to stderr.
pub fn model_dir_for(model_id: &str, data_dir: &Path) -> Option<PathBuf> {
    let executable = installed_share::current_executable();
    model_dir_for_executable(model_id, data_dir, executable.as_deref())
}

/// The resolver with the executable injected, so a test can place a fixture
/// install layout (a CLI under `bin/`, a provider bundle beside it) and ask
/// from either executable. `None` searches the configured directory only.
pub(super) fn model_dir_for_executable(
    model_id: &str,
    data_dir: &Path,
    executable: Option<&Path>,
) -> Option<PathBuf> {
    let searched = installed_share::model_search_dirs(model_id, data_dir, executable);
    // Slot 1: the configured directory; slot 2: the installed share.
    for (dir, source) in searched.iter().zip(["configured", "installed share"]) {
        if let Some(found) = verified(dir, model_id, source) {
            return Some(found);
        }
    }
    None
}
