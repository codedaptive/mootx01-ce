// SnapshotRegistryOps+DecodeRegistryHlc.swift
//
// The snapshot registry's HLC decode, from the full-precision
// `physical_time`, `logical_count` and `node_id` columns (never from the
// packed `hlc` column, which keeps only 40 bits of physical time).
//
// Decode rules: an absent column or `.null` reads 0; any
// other value case, or a logical or node value outside `Int32`
// (`Int32(exactly:)`), is a corrupt stored value and throws. The columns
// are checked in the order physical, logical, node, and the error names
// the first one that fails. The Rust port (`decode_registry_hlc.rs`) uses
// the same decode rules.

import Foundation
import SubstrateTypes

extension SnapshotRegistryOps {

    /// Builds a registry row's HLC from its three full-precision columns.
    /// `listSnapshots` decodes with it; `GCPin.minimumRetainableHlc` reads it
    /// through `listSnapshots`.
    ///
    /// An absent column or `.null` reads 0. A row written before the columns
    /// existed holds their NOT NULL DEFAULT 0 after the addColumn backfill
    /// (SPEC I-7b (a)), so it reads as HLC zero, which pins every row at or
    /// above zero, the safe side for GC.
    ///
    /// - Throws: `StorageError.corruptStoredValue` naming
    ///   `snapshot_registry` and the first failing column, for a column of
    ///   any other value case or a logical or node value outside `Int32`.
    static func decodeRegistryHlc(_ row: StorageRow) throws -> HLC {
        let physical = try registryInt(row, "physical_time")
        let logical = try registryInt32(row, "logical_count")
        let node = try registryInt32(row, "node_id")
        return HLC(physicalTime: physical, logicalCount: logical, nodeID: node)
    }

    /// One HLC component column: `.int(v)` is v, absent or `.null` is 0,
    /// any other case throws.
    private static func registryInt(_ row: StorageRow, _ column: String) throws -> Int64 {
        switch row[column] {
        case .int(let v): return v
        case .none, .null: return 0
        case .some(let other): throw corruptRegistryValue(column, other)
        }
    }

    /// A logical or node column, which must also fit `Int32` exactly.
    private static func registryInt32(_ row: StorageRow, _ column: String) throws -> Int32 {
        let value = try registryInt(row, column)
        guard let narrow = Int32(exactly: value) else { throw corruptRegistryValue(column, .int(value)) }
        return narrow
    }
}
