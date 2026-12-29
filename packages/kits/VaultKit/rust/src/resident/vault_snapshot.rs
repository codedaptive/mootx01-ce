//! `vault_snapshot`: every `.md` file's modification time under a vault root.

use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::time::SystemTime;

/// Every `.md` file under `root`, keyed by its vault-relative path with `/`
/// separators, with its modification time (`None` when it cannot be read).
///
/// The root is resolved through symlinks first, so a symlinked root keeps its
/// nested paths; a root that cannot be resolved gives an empty map. Entries
/// whose name starts with `.` (hidden files and folders) and symbolic links
/// are skipped: the adapter refuses symlinks on import, so they would only
/// raise spurious poll events. A folder that cannot be listed is skipped.
pub(crate) fn vault_snapshot(root: &Path) -> HashMap<String, Option<SystemTime>> {
    let mut snapshot = HashMap::new();
    if let Ok(resolved) = fs::canonicalize(root) {
        collect(&resolved, &resolved, &mut snapshot);
    }
    snapshot
}

fn collect(dir: &Path, root: &Path, snapshot: &mut HashMap<String, Option<SystemTime>>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        if entry.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        let path = entry.path();
        let Ok(metadata) = fs::symlink_metadata(&path) else { continue };
        if metadata.is_dir() {
            collect(&path, root, snapshot);
        } else if metadata.is_file() && path.extension().is_some_and(|ext| ext == "md") {
            let Ok(relative) = path.strip_prefix(root) else { continue };
            let key = relative.components()
                .map(|part| part.as_os_str().to_string_lossy())
                .collect::<Vec<_>>()
                .join("/");
            snapshot.insert(key, metadata.modified().ok());
        }
    }
}
