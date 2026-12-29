//! `SnapshotDelta`: the difference between two vault snapshots.

use std::collections::HashMap;

/// The difference between two vault snapshots (a value such as a modification
/// time, keyed by vault-relative path).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SnapshotDelta {
    /// Paths in `current` that are new (absent from `previous`) or whose value
    /// differs from `previous`, sorted ascending.
    pub changed: Vec<String>,
    /// Paths in `previous` that are absent from `current`, sorted ascending.
    pub deleted: Vec<String>,
}

impl SnapshotDelta {
    /// Compare two snapshots. Both lists are sorted, so the result does not
    /// depend on map iteration order.
    pub fn between<V: PartialEq>(previous: &HashMap<String, V>, current: &HashMap<String, V>) -> Self {
        let mut changed: Vec<String> = current
            .iter()
            .filter(|(path, value)| previous.get(*path) != Some(*value))
            .map(|(path, _)| path.clone())
            .collect();
        let mut deleted: Vec<String> =
            previous.keys().filter(|path| !current.contains_key(*path)).cloned().collect();
        changed.sort();
        deleted.sort();
        Self { changed, deleted }
    }
}
