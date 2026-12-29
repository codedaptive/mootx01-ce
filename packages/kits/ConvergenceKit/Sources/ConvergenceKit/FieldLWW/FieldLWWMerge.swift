// FieldLWWMerge.swift
//
// Pure, stateless merge logic for the `fieldLevelLWW` conflict policy.
//
// COLUMN ORDERING:
// Stamped writes select the highest HLC per column. Equal HLCs apply the
// incoming value; convergence assumes equal stamps identify the same write.
// Unstamped body columns initialise only columns with no local HLC and do
// not acquire a stamp. Only an omitted map uses row-grain ordering.
//
// TOMBSTONE INTERPLAY (edit-beats-delete):
// A tombstone HLC beats a local column HLC only when the tombstone
// HLC is >= ALL local column HLCs. If even one local column has an HLC
// strictly greater than the tombstone, the row was edited after the
// delete — the edit wins and the row is preserved. This is the
// "edit-beats-delete" rule. An empty local column HLC map means the
// row has never been field-LWW written; tombstone wins unconditionally.
//
// WHY NOT compare the tombstone to the row-grain HLC from _ck_sync_meta:
// _ck_sync_meta stores the row-grain HLC of the last full-row write.
// Under fieldLevelLWW, columns may be written at different times, and a
// tombstone that arrives between two column writes should beat the earlier
// write but lose to the later one. The row-grain HLC cannot express that,
// so the comparison uses column-grain HLCs.
//
// WHY array/blob columns merge atomically:
// See ColumnHLCMap.swift — no sub-field addressing protocol exists.
// The whole column value wins or loses as one unit.

import Foundation
import PersistenceKit
import SubstrateTypes

// MARK: - FieldLWWMerge

/// Pure, stateless merge logic for the `fieldLevelLWW` conflict policy.
///
/// All functions are static. No state is held; inputs and outputs are
/// value types. This makes the merge trivially testable and composable.
public enum FieldLWWMerge {

    // MARK: - Column merge

    /// Compute which incoming columns apply and the column HLCs to persist.
    ///
    /// An omitted map (`nil`) compares every column at `incomingRowHLC` and
    /// persists that stamp for each applied column. A present map, including
    /// an empty map, uses only the stamps it carries:
    /// - A locally stamped column without an incoming entry is skipped.
    /// - A locally stamped column with an incoming entry applies iff the
    ///   incoming stamp is at least the local stamp, and keeps the winner.
    /// - A column without a local stamp always applies. Its incoming stamp
    ///   is persisted if present; otherwise it remains unstamped.
    ///
    /// Thus an absent row receives the whole body, while unchanged body
    /// columns cannot overwrite locally stamped edits. Local stamps for
    /// skipped columns are preserved. The caller persists the returned map
    /// alongside the applied values through `ColumnHLCStore`.
    ///
    /// Stamp comparison uses `PackedHLC`'s full-width physicalTime,
    /// logicalCount and nodeID ordering; equal stamps apply the incoming value.
    ///
    /// - Parameters:
    ///   - incomingValues: Full row values from the incoming SyncRecord.
    ///   - incomingColumnHLCs: Wire-carried map; nil alone selects row-grain LWW.
    ///   - incomingRowHLC: Row-grain stamp used only when the map is nil.
    ///   - localColumnHLCs: Local per-column stamps, empty on first receive.
    /// - Returns: The columns to apply and the updated per-column map to persist.
    public static func merge(
        incomingValues: [String: TypedValue],
        incomingColumnHLCs: ColumnHLCMap?,
        incomingRowHLC: PackedHLC,
        localColumnHLCs: ColumnHLCMap
    ) -> (columnsToApply: [String: TypedValue], updatedColumnHLCs: ColumnHLCMap) {
        var columnsToApply: [String: TypedValue] = [:]
        var updatedEntries = localColumnHLCs.entries

        for (column, value) in incomingValues {
            let incomingColumnHLC: PackedHLC?
            if let incomingColumnHLCs {
                incomingColumnHLC = incomingColumnHLCs.entries[column]
            } else {
                incomingColumnHLC = incomingRowHLC
            }

            if let local = localColumnHLCs.entries[column] {
                guard let incomingColumnHLC, incomingColumnHLC >= local else { continue }
            }

            columnsToApply[column] = value
            if let incomingColumnHLC {
                updatedEntries[column] = incomingColumnHLC
            }
        }

        return (columnsToApply, ColumnHLCMap(entries: updatedEntries))
    }

    // MARK: - Tombstone interplay (edit-beats-delete)

    /// Decide whether an incoming tombstone should delete the local row.
    ///
    /// The tombstone wins (returns `true`, caller should delete) iff its
    /// HLC is >= ALL local per-column HLCs. If even one column has an
    /// HLC strictly greater than the tombstone, the row was edited after
    /// the delete — the edit wins and the row is preserved.
    ///
    /// WHY >= and not >:
    /// A tie (tombstoneHLC == every local column HLC) means the delete
    /// and the last edit have the same HLC — this should not happen in a
    /// correctly functioning system (HLC ticks are monotonic), but when
    /// it does the tombstone wins (>= not >) to ensure the replica
    /// eventually converges on deletion rather than staying split.
    ///
    /// WHY empty local map → tombstone wins:
    /// An empty `localColumnHLCs` means this row has never been written
    /// under fieldLevelLWW (e.g., it was created before fieldLevelLWW
    /// was enabled, or is tracked only at the row grain). In this case
    /// there are no column-grain edits to protect, so the tombstone wins
    /// unconditionally — consistent with the `lastWriterWinsByHLC`
    /// tombstone gate used for row-grain HLCs.
    ///
    /// - Parameters:
    ///   - tombstoneHLC: The HLC carried by the incoming delete record.
    ///   - localColumnHLCs: The local per-column HLC map from ColumnHLCStore.
    /// - Returns: `true` if the tombstone wins (caller should delete the row);
    ///   `false` if a local edit beats the delete (caller should keep the row).
    public static func tombstoneWins(
        tombstoneHLC: PackedHLC,
        localColumnHLCs: ColumnHLCMap
    ) -> Bool {
        // No column-grain edits on record — tombstone wins.
        if localColumnHLCs.isEmpty { return true }

        // Tombstone wins iff its HLC is >= every local column HLC.
        // A single column with a higher HLC is enough to keep the row.
        for (_, localHLC) in localColumnHLCs.entries {
            if localHLC > tombstoneHLC {
                return false // edit-beats-delete: this column was written later
            }
        }
        return true
    }
}
