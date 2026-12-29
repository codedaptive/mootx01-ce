//! `count_vault_notes`: the notes in a vault folder.

use std::fs;
use std::path::Path;

/// The entries under `vault` whose extension is exactly `md`, as Swift's
/// `countVaultMdFiles` enumerates them with `.skipsHiddenFiles`: every entry
/// counts, a directory included, and an entry whose name begins with `.` is
/// skipped and not descended into. A symlink counts by its own name and is
/// never followed. A vault that cannot be read has no notes.
pub fn count_vault_notes(vault: &Path) -> i64 {
    let Ok(entries) = fs::read_dir(vault) else { return 0 };
    entries
        .flatten()
        .filter(|entry| !entry.file_name().to_string_lossy().starts_with('.'))
        .map(|entry| {
            let path = entry.path();
            let own = i64::from(path.extension().is_some_and(|extension| extension == "md"));
            let nested = if entry.file_type().is_ok_and(|kind| kind.is_dir()) { count_vault_notes(&path) } else { 0 };
            own + nested
        })
        .sum()
}
