//! commands/serve/known_private_paths.rs — `known_private_paths`, the paths of a record a skipped mount's message can print.

use std::path::PathBuf;

use genius_locus_kit::EstateRecord;

/// The paths of `record` that a skipped mount's typed message can print: the estate's
/// directory (`no estate at <dir>`) and database path (the pre-encryption orphan refusal
/// names `<db>.pre-encryption`). Every other estate file lives inside the directory,
/// so the directory covers it. A symbolic link can also be printed under its resolved
/// spelling, so each path's `fs::canonicalize` form follows when the resolve succeeds.
/// Each nonempty path contributes its actual quoted Debug rendering before its Display
/// spelling: non-UTF-8 bytes cannot be recovered from the lossy Display string. Repeated
/// spellings are left out; `redact_private_metadata_with_paths` orders them longest first.
pub(super) fn known_private_paths(record: &EstateRecord) -> Vec<String> {
    let written = [record.directory.clone(), record.database_path()];
    let resolved: Vec<PathBuf> = written.iter().filter_map(|path| std::fs::canonicalize(path).ok()).collect();
    let mut paths: Vec<String> = Vec::new();
    for path in written.iter().chain(resolved.iter()).filter(|path| !path.as_os_str().is_empty()) {
        for shown in [format!("{path:?}"), path.display().to_string()] {
            if !paths.contains(&shown) {
                paths.push(shown);
            }
        }
    }
    paths
}
