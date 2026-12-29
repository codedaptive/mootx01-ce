use std::path::{Path, PathBuf};

use super::data_trash_targets;

pub(super) fn external_estate_files(configuration: &Path, registered_estate_files: &[PathBuf]) -> Vec<PathBuf> {
    data_trash_targets(configuration, registered_estate_files)
        .into_iter()
        .filter(|target| target != configuration)
        .collect()
}
