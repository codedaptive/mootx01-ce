import Foundation

/// The difference between two vault snapshots (modification dates keyed by
/// vault-relative path).
enum VaultSnapshotDelta {

    /// Compare two snapshots.
    ///
    /// - `changed`: paths in `current` that are new (absent from `previous`) or
    ///   whose modification date differs from `previous`.
    /// - `deleted`: paths seen in `previous` and absent from `current`.
    ///
    /// Each array's order is unspecified (dictionary iteration order).
    static func between(previous: [String: Date], current: [String: Date]) -> (changed: [String], deleted: [String]) {
        var changed: [String] = []
        var deleted: [String] = []

        // Changed or new files.
        for (path, date) in current {
            if let prev = previous[path] {
                if date != prev { changed.append(path) }
            } else {
                changed.append(path)  // new file
            }
        }
        // Deleted files (present in previous, absent in current).
        for path in previous.keys where current[path] == nil {
            deleted.append(path)
        }
        return (changed, deleted)
    }
}
