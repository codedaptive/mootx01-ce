use std::path::{Path, PathBuf};

/// Return every existing external owned file followed by the controlled
/// configuration directory. Paths are deduplicated without canonicalising
/// symlinks: the catalog-owned directory entry is the deletion boundary.
pub(super) fn data_trash_targets(configuration: &Path, registered_estate_files: &[PathBuf]) -> Vec<PathBuf> {
    let mut targets: Vec<PathBuf> = registered_estate_files
        .iter()
        .filter(|file| file.exists() && !file.starts_with(configuration))
        .cloned()
        .collect();
    targets.sort();
    targets.dedup();
    if configuration.exists() {
        targets.push(configuration.to_path_buf());
    }
    targets
}
