import ConvergenceKit
import PersistenceKit

extension DerivationSyncStorage {
    /// True when `change` is an update whose changed columns are all excluded from sync
    /// for its table in `DerivationTransferTables.tables` (an empty set counts, as in
    /// ConvergenceKit's rule for updates with nothing to send; a table with no excluded columns never matches). Such a change carries
    /// nothing a peer stores, so the observer neither sends it nor turns it into a
    /// retraction, whatever the source drawer's state when the observer runs. Unknown
    /// changed columns (nil) mean the whole row changed, so the answer is false.
    static func isLocalOnlyUpdate(_ change: TableChange) -> Bool {
        guard change.event == .update, let changed = change.changedColumns,
              let excluded = DerivationTransferTables.tables.first(where: { $0.name == change.table })?
                .excludedColumns, !excluded.isEmpty else { return false }
        return changed.allSatisfy { excluded.contains($0) }
    }
}
