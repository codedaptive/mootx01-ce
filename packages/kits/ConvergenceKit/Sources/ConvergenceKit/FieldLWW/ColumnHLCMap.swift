// ColumnHLCMap.swift
//
// Per-column HLC map for the fieldLevelLWW conflict policy.
//
// Stores one PackedHLC per column name. Used in two ways:
//
//   1. On the wire (SyncRecord.columnHLCs): the sender stamps the HLC
//      at which each column was last written. The receiver applies a
//      column only when the incoming HLC is >= the local column HLC
//      (newest-per-column LWW).
//
//   2. In the outbox (OutboxEntry.columnHLCsData): outbox coalescing
//      merges two entries for the same (table, row) by keeping the
//      highest HLC per column so that no column update is silently
//      discarded when a hot row is written faster than the push cycle.
//
// WHY an `entries` key (not a flat dictionary at the top level):
// The named wrapper makes the JSON shape {"entries": {...}} explicit and leaves
// room for a future version field. A flat dictionary would encode the same
// bytes today, but the wire shape would then be implicit.
//
// WHY array/blob columns are atomic:
// fieldLevelLWW applies "column iff incoming HLC >= local HLC" per
// column. For scalar (text, int, float, uuid, timestamp) columns this
// is field-level granularity. Array and blob columns are one atomic
// unit: the whole column wins or loses, because there is no sub-field
// addressing protocol. They are already stored as opaque blobs in
// PersistenceKit rows.
//
// WHY PackedHLC (not a bare Int64):
// PackedHLC is the Codable wire type for HLC values. Using it keeps the JSON
// encoding identical to the other HLC fields on the wire (C-8).

import Foundation
import SubstrateTypes

// MARK: - ColumnHLCMap

/// Compact column→HLC map for the `fieldLevelLWW` conflict policy.
///
/// Each entry maps a column name to the packed HLC at which that column
/// was last written. A missing entry means the receiver has not seen any
/// write for that column under fieldLevelLWW. Treat it as "negative
/// infinity": any incoming HLC wins.
///
/// `Codable` with an `entries` key so the JSON wire shape is:
/// ```json
/// {"entries": {"columnA": {"physicalTime":…,"logicalCount":…,"nodeID":…}}}
/// ```
/// This matches the Rust `ColumnHLCMap { entries: BTreeMap<String, PackedHLC> }`
/// serialisation for cross-port parity (C-8).
public struct ColumnHLCMap: Sendable, Codable, Equatable {

    /// Explicit CodingKeys matching the wire key and the Rust struct field name.
    private enum CodingKeys: String, CodingKey {
        case entries
    }

    /// Column name → packed HLC. Keys are application column names exactly as
    /// they appear in PersistenceKit rows.
    public var entries: [String: PackedHLC]

    public init(entries: [String: PackedHLC] = [:]) {
        self.entries = entries
    }

    // MARK: - Merge (outbox coalescing)

    /// Merge two ColumnHLCMaps, keeping the highest HLC per column.
    ///
    /// Used by outbox coalescing: when a newer outbox entry for the
    /// same (table, row) replaces a stale one, the column HLC maps are
    /// merged so that columns present only in the older entry are not
    /// silently discarded.
    ///
    /// Commutativity: `a.merge(with: b)` and `b.merge(with: a)` produce
    /// the same result because the maximum HLC per column is picked with
    /// the lexicographic PackedHLC ordering (physicalTime, then logicalCount,
    /// then nodeID).
    ///
    /// - Parameter other: The other map to merge with.
    /// - Returns: A new map containing all columns from both maps, with
    ///   the higher HLC for each column where both maps have an entry.
    public func merge(with other: ColumnHLCMap) -> ColumnHLCMap {
        var result = entries
        for (column, otherHLC) in other.entries {
            if let existing = result[column] {
                // Keep the higher HLC (PackedHLC ordering, see PackedHLC+Comparable.swift).
                if otherHLC > existing {
                    result[column] = otherHLC
                }
            } else {
                result[column] = otherHLC
            }
        }
        return ColumnHLCMap(entries: result)
    }

    // MARK: - Stamp (capture-time recording)

    /// Return a new ColumnHLCMap stamping all given column keys with `hlc`.
    ///
    /// Used when a local write is captured. The capture path passes only the
    /// changed columns when `TableChange.changedColumns` is present, and every
    /// projected column when it is absent. Each key in `keys` gets the same
    /// capture HLC.
    ///
    /// - Parameters:
    ///   - keys: Column names to stamp.
    ///   - hlc: The HLC to assign to all stamped columns.
    /// - Returns: A new map with every key mapped to `hlc`.
    public static func stampAll(keys: some Sequence<String>, hlc: PackedHLC) -> ColumnHLCMap {
        var entries: [String: PackedHLC] = [:]
        for key in keys {
            entries[key] = hlc
        }
        return ColumnHLCMap(entries: entries)
    }

    // MARK: - Convenience

    public var isEmpty: Bool { entries.isEmpty }
}
