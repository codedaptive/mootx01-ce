// SnapshotRegistryOps+CorruptRegistryValue.swift
//
// The error for a snapshot registry column that does not decode.

import Foundation
import SubstrateTypes

extension SnapshotRegistryOps {

    /// The error for a corrupt registry column, used by both decodes: the
    /// HLC columns in `decodeRegistryHlc` and `snapshot_id` / `created_at` in
    /// `decodeSnapshotRecord`. `storedText` is the stored value as text: a
    /// text value verbatim, as the SQLite reader reports it; an integer as
    /// its decimal digits, this registry's own form; any other value its type
    /// name (`TypedValue.typeDescription`). An absent column (nil) reads
    /// "null", the same as `.null`.
    static func corruptRegistryValue(_ column: String, _ value: TypedValue?) -> StorageError {
        let storedText: String
        switch value ?? .null {
        case .text(let s): storedText = s
        case .int(let v): storedText = String(v)
        case let other: storedText = other.typeDescription
        }
        return .corruptStoredValue(table: SnapshotTables.registry, column: column, storedText: storedText)
    }
}
