//! `FailedImport`: an outstanding failed vault import, retried with its scope.

use std::collections::HashSet;

/// A failed vault import the next attempt retries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FailedImport {
    /// The vault-relative paths the failed import covered; `None` means the
    /// whole vault.
    pub paths: Option<HashSet<String>>,
    /// Prevents an older in-flight success from clearing a newer failure.
    pub generation: u64,
    /// Whether the failed attempt required startup row classification, which
    /// retries retain.
    pub classify_startup_notes: bool,
}

impl FailedImport {
    /// Merge an outstanding failure's paths into an attempt's `paths`. A
    /// whole-vault scope (`None`) on either side covers all paths.
    pub fn import_paths(failure: Option<&FailedImport>, paths: Option<HashSet<String>>) -> Option<HashSet<String>> {
        let Some(failure) = failure else { return paths };
        let (paths, failed) = (paths?, failure.paths.as_ref()?);
        Some(paths.union(failed).cloned().collect())
    }
}
