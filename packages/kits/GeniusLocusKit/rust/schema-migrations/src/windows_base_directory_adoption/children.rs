// The legacy base's sorted child names, shared by the pending check and the run.

use std::fs;
use std::path::Path;

/// The old base's child names, sorted so a run's reported order and its
/// rename order are the same on every host. `None` when the directory cannot
/// be read at all (absent, or not a directory).
pub(super) fn children(legacy_base: &Path) -> Option<Vec<String>> {
    let mut names: Vec<String> = fs::read_dir(legacy_base)
        .ok()?
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect();
    names.sort();
    Some(names)
}
