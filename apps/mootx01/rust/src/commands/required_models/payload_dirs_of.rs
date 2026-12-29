//! commands/required_models/payload_dirs_of.rs — the models directory of a release payload directory.

use std::path::{Path, PathBuf};

/// The models directory of a release payload directory (an extracted archive).
pub fn payload_dirs_of(payload: &Path) -> Vec<PathBuf> {
    vec![payload.join("share").join("mootx01").join("models")]
}
