// DecodedRecord+AsSyncRecord.swift
//
// DecodedRecord → SyncRecord conversion, used by `pull()` (PullCycle.swift)
// to hold a future-schema record in the pending-skew queue.

import Foundation
import ConvergenceKit

extension DecodedRecord {
    /// Convert this DecodedRecord to a SyncRecord for storage in the
    /// pending-skew queue.
    ///
    /// Event kind is conservative: tombstones map to `.delete` (syncDeleted = true);
    /// live records map to `.update`. applyInbound decides insert versus update
    /// from the conflict policy and the receiver's row, not from the event kind,
    /// so `.update` replays correctly under every policy: `appendOnly` and
    /// `localWins` insert only when the row is absent, and the other policies
    /// write the row whether or not it exists.
    ///
    /// The full column-HLC map is preserved so replay restores per-column
    /// ordering for fieldLevelLWW tables.
    func asSyncRecord() -> SyncRecord {
        SyncRecord(
            table: table,
            event: isTombstone ? .delete : .update,
            rowKey: rowKey,
            values: values.isEmpty ? nil : SyncValueMap(values),
            hlc: PackedHLC(syncMeta.hlc),
            schemaVersion: syncMeta.schemaVersion,
            kitID: syncMeta.kitID,
            syncDeleted: isTombstone ? true : nil,
            columnHLCs: columnHLCs
        )
    }
}
