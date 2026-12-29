// DirtySet.swift
//
// Dirty-row accumulator for incremental replication (§6).
// Over 150 lines: one actor whose private dirt sets every method shares, kept whole.

import Foundation
import MootProductIdentity
import PersistenceKit
import SubstrateTypes
import OSLog

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "PersistenceKitReplication")

// MARK: - DirtySet

/// Actor that accumulates dirty (table, pk) pairs from a StorageObserver
/// subscription and provides a drain operation for sync runs.
///
/// The actor is the single mutable state owner for the dirty-set; the
/// AsyncStream consumer task feeds into it via `accumulate(_:)`. No lock
/// is needed — the actor serialises all access.
public actor DirtySet {
    private var entries: Set<DirtyKey> = []

    /// Tables with an observed change whose row could not be identified.
    /// See `DirtyDrain.rescanTables`.
    private var rescanTables: Set<String> = []

    /// Tables with an observed change that can be neither identified nor
    /// reconciled. See `DirtyDrain.unresolvableTables`.
    private var unresolvableTables: Set<String> = []

    // The primary-key column names per table, populated from the schema at
    // session start. Extracts PK values from the TableChange values dict.
    private let primaryKeys: [String: [String]]

    /// Create a DirtySet for the given schema. The schema is used only to
    /// extract primary-key column names per table; it is not retained after init.
    public init(schema: SchemaDeclaration) {
        var pks: [String: [String]] = [:]
        for table in schema.tables {
            pks[table.name] = table.primaryKey
        }
        self.primaryKeys = pks
    }

    /// Record a change for replication. Called from the observer consumer task.
    ///
    /// BINDING INVARIANT: a change this method observes is never treated as no
    /// change. It resolves to one of three outcomes, and the two fallbacks are
    /// the reason updates and deletes reach the replica at all:
    ///
    /// 1. **Row dirt.** The change carried every primary-key column, so the
    ///    exact row is recorded. Inserts, updates, and deletes all add the same
    ///    DirtyKey; at sync time the re-scan determines intent — absent in the
    ///    source means delete at the destination, present means upsert.
    /// 2. **Table dirt.** `values` is absent or missing a primary-key column,
    ///    or an update's changed columns are unknown or include a primary-key
    ///    column. Record the TABLE for whole-table reconciliation: the row
    ///    cannot be named, or its post-update key cannot identify the old row
    ///    that must be removed from the destination.
    /// 3. **Unresolvable.** The table declares no primary key, so there is no
    ///    column set to reconcile source against destination on. Recorded as
    ///    unresolvable, which holds the audit watermark back for the cycle
    ///    rather than letting it advance past work that was not done.
    ///
    /// A change for a table absent from this session's schema is still ignored:
    /// that table is not ours to replicate, which is a scope judgement, not a
    /// failure to resolve.
    func accumulate(_ change: TableChange) {
        guard let pkCols = primaryKeys[change.table] else {
            // Change for a table not in our schema — not ours to replicate.
            return
        }
        guard !pkCols.isEmpty else {
            // No declared primary key: neither naming nor reconciliation is
            // possible. Surface it rather than swallowing it.
            log.error(
                "incrementalReplication: change on '\(change.table)' cannot be resolved — the table declares no primary key; cycle will be reported incomplete"
            )
            unresolvableTables.insert(change.table)
            return
        }
        if change.event == .update {
            // Fold only ASCII identifier letters, matching SQLite's resolution
            // even when changedColumns retains the caller's SET spelling.
            let primaryKeyNames = Set(pkCols.map { name in
                name.utf8.map { (65...90).contains($0) ? $0 + 32 : $0 }
            })
            guard let changedColumns = change.changedColumns,
                  !changedColumns.contains(where: { name in
                      primaryKeyNames.contains(name.utf8.map { (65...90).contains($0) ? $0 + 32 : $0 })
                  }) else {
                rescanTables.insert(change.table)
                return
            }
        }
        // Stored update values can identify row dirt only when the primary
        // key is known to be unchanged. Missing values still require a rescan.
        guard let values = change.values else {
            log.info(
                "incrementalReplication: change on '\(change.table)' carries no values; marking the whole table for re-scan"
            )
            rescanTables.insert(change.table)
            return
        }
        var pkValues: [String: TypedValue] = [:]
        for col in pkCols {
            if let v = values[col] {
                pkValues[col] = v
            } else {
                // Values present but not carrying the full key — same remedy as
                // no values at all: the row is unnameable, the table is not.
                log.info(
                    "incrementalReplication: change on '\(change.table)' is missing PK column '\(col)'; marking the whole table for re-scan"
                )
                rescanTables.insert(change.table)
                return
            }
        }
        let key = DirtyKey(table: change.table, pkValues: pkValues)
        entries.insert(key)
    }

    /// Drain everything accumulated since the last drain, sorted for
    /// deterministic sync ordering. All three sets are cleared atomically —
    /// see `DirtyDrain`.
    func drain() -> DirtyDrain {
        let drained = DirtyDrain(
            keys: entries.sorted(),
            rescanTables: rescanTables.sorted(),
            unresolvableTables: unresolvableTables.sorted()
        )
        entries.removeAll()
        rescanTables.removeAll()
        unresolvableTables.removeAll()
        return drained
    }

    /// Restore previously-drained keys into the dirty-set after a failed sync run.
    ///
    /// RETRY-PRESERVATION CONTRACT: when sync aborts after a drain, the caller
    /// restores the drained keys so a subsequent retry re-attempts the same rows.
    ///
    /// Union semantics: keys dirtied DURING the failed run (accumulated between
    /// the drain and the restore call) are preserved unchanged. Restored keys
    /// that are already present (newer dirt for the same row) are NOT overwritten
    /// — `Set.insert` is a no-op when the element already exists. This is correct:
    /// a key already in the set means a newer observer event dirtied the same row
    /// after the drain; that newer event subsumes the restored one, and retrying
    /// with it is safe and sufficient.
    ///
    /// All three resolutions are restored together. Restoring only the keys
    /// would drop the table-granularity dirt on a failed run, which is the same
    /// silent loss this session exists to prevent — just moved to the retry path.
    func restore(_ drained: DirtyDrain) {
        for key in drained.keys {
            entries.insert(key)
        }
        rescanTables.formUnion(drained.rescanTables)
        unresolvableTables.formUnion(drained.unresolvableTables)
    }

    /// Count of individually-named dirty rows — for logging and tests. Table-
    /// granularity dirt is deliberately NOT counted here: one entry stands for
    /// an unknown number of rows, so folding it into this number would make the
    /// count mean two different things. Use `pendingRescanTables()` for that.
    func count() -> Int { entries.count }

    /// Tables awaiting a whole-table re-scan, sorted — for logging and tests.
    func pendingRescanTables() -> [String] { rescanTables.sorted() }

    /// Tables carrying a change that can be neither named nor reconciled,
    /// sorted — for logging and tests.
    func pendingUnresolvableTables() -> [String] { unresolvableTables.sorted() }
}
