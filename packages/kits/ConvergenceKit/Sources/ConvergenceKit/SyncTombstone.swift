// SyncTombstone.swift
//
// Shared tombstone constants for both CloudKit and Federation backends.
//
// WHY tombstones: naive CKRecord.ID deletion carries no record type,
// causing fan-out across every non-pushOnly manifest table.
// A typed tombstone CKRecord (`kitID_tableName`, `moot_sync_deleted=1`)
// restores the routing guarantee. The delete HLC is carried in `moot_sync_hlc`
// so the receiver can apply the same last-writer-wins-by-HLC gate that
// guards regular upserts.
//
// WHY the HLC persists after hard-delete: after a delete, the application
// row is gone. Without the tombstone HLC in the side table, a stale insert
// for the same (table, rowKey) would find `localHLC = nil` and be accepted,
// resurrecting a row that a newer delete had removed. The tombstone HLC
// in the side table (`_ck_sync_meta` / `_fed_sync_meta`) provides the
// comparison point that blocks stale resurrections.
//
// WHY the GC retention window matters: a tombstone HLC can only be compacted
// once every peer that could hold a stale insert for that row has had a
// chance to sync. The retention window must exceed the longest offline
// window the product supports. It must also strictly exceed
// SlotLongInactivityWindow (SlotLongInactivityWindow.swift): compacting a tombstone before
// a device's slot can expire would open a resurrection window for devices
// that are still inside the eviction window.

/// Shared tombstone keys and GC parameters. Used by both the CloudKit
/// and Federation sync backends.
public enum SyncTombstone {

    /// The CKRecord field key that marks a record as a delete tombstone.
    /// Value is 1 (NSNumber) when set.
    /// Kept as an alias for the shared metadata vocabulary so existing
    /// tombstone call sites remain coupled to the same canonical key set.
    public static let deletedFieldKey = SyncMetadataField.deleted

    /// Minimum seconds a tombstone HLC entry persists in the side table
    /// before GC may compact it. 90 days (7 776 000 seconds).
    ///
    /// This value MUST STRICTLY exceed `SlotLongInactivityWindow` (30
    /// days, SlotLongInactivityWindow.swift): a device idle just under the eviction
    /// window can return, re-enroll, and pull — and must still find
    /// every tombstone minted while it was away, or deleted rows would
    /// silently resurrect from its stale local copy. Equality is NOT
    /// sufficient (a device evicted at exactly the window boundary
    /// could race a GC sweep at the same boundary), so retention is 3×
    /// the eviction window. If the eviction window ever changes, this
    /// constant must move with it, staying strictly greater.
    ///
    /// WHY seconds (not Date): the side table stores HLC physical-time
    /// in milliseconds since epoch. GC multiplies this value by 1 000 and
    /// compares the result with the HLC physical time in milliseconds.
    public static let gcRetentionSeconds: Int64 = 7_776_000
}
